//! Joint source-event participant domains. The actual original statement's
//! attributed relational constraints are checked against independently
//! measured target geometry/structure. Ambiguous names, unresolved links,
//! incompatible assignments and absent observations stay separate.
use super::*;
use std::collections::VecDeque;

struct Constraint{a:usize,b:usize,predicate:String,negative:bool,atom:Value}
#[derive(Clone,Serialize)]
struct Binding{role:usize,occurrence:Option<String>,candidate_support:Vec<Value>,source_refs:Vec<SourceRef>,supported:bool}
#[derive(Clone,Serialize)]
struct Assignment{bindings:Vec<Binding>,comparisons:Vec<Value>,opposed:bool}
pub(super) struct ResultFrame{pub args:Vec<Value>,pub refs:Vec<SourceRef>,pub complete:bool,pub anchor:bool,pub extra:usize,pub unresolved:usize,pub receipt:Value}

fn constraints(meaning:&Value,args:&[Arg])->Vec<Constraint>{
    let mut names=BTreeMap::<String,Vec<usize>>::new();
    for(i,a)in args.iter().enumerate(){names.entry(norm(&a.original)).or_default().push(i);}
    let mut out=vec![];let mut seen=BTreeSet::new();
    for a in meaning["atoms"].as_array().into_iter().flatten(){
        let Some(p)=a["predicate"].as_str().filter(|v|!v.is_empty()&&!v.starts_with("event_"))else{continue;};
        let Some(v)=a["arguments"].as_array().filter(|v|v.len()==2)else{continue;};
        let(Some(x),Some(y))=(v[0].as_str(),v[1].as_str())else{continue;};
        let (Some(xs),Some(ys))=(names.get(&norm(x)),names.get(&norm(y)))else{continue;};
        // A repeated source surface does not identify a particular native
        // argument slot. Keep it unresolved instead of guessing its role.
        if xs.len()!=1||ys.len()!=1||xs[0]==ys[0]{continue;}
        let key=(xs[0],ys[0],p.to_owned(),a["negative"]==true);
        if seen.insert(key.clone()){out.push(Constraint{a:key.0,b:key.1,predicate:key.2,negative:key.3,atom:a.clone()});}
    }out
}
fn take(work:&mut u64)->bool{if *work==0{false}else{*work-=1;true}}
fn reserve(v:&Value,resident:&mut u64,memory:u64)->Result<bool,String>{
    let n=crate::cognition::engineering::resident_bytes(v)?.saturating_mul(2);
    if resident.saturating_add(n)>memory{return Ok(false);}*resident+=n;Ok(true)
}
fn refs(v:&Value)->Vec<SourceRef>{
    serde_json::from_value(v["actualOriginalTargetConstraintFactReferences"].clone()).unwrap_or_default()
}
fn supported(v:&Value)->bool{
    v["actualIndependentTargetConstraintSearchComplete"]==true&&v["actualOriginalTargetSupportingRelationIds"].as_array().is_some_and(|x|!x.is_empty())&&v["actualOriginalTargetOpposingRelationIds"].as_array().is_some_and(Vec::is_empty)
}
fn opposed(v:&Value)->bool{
    v["actualIndependentTargetConstraintSearchComplete"]==true&&v["actualOriginalTargetOpposingRelationIds"].as_array().is_some_and(|x|!x.is_empty())&&v["actualOriginalTargetSupportingRelationIds"].as_array().is_some_and(Vec::is_empty)
}

/// A relation to an arbitrary other scene region is insufficient context.
/// Find a path from the candidate to another selected actual participant.
/// Only exact structural channels may form intermediary paths; dense
/// positional geometry can corroborate an immediate pair only.
fn context_path(scene:&Scene,start:&str,end:&str,index:&BTreeMap<&str,Vec<&Relation>>,claim_refs:&[SourceRef],work:&mut u64,c:&AtomicBool)->Result<(Option<(Vec<SourceRef>,Value)>,bool),String>{
    if start==end{return Ok((None,true));}
    let Some(a)=scene.occurrences.get(start)else{return Ok((None,true));};
    let Some(b)=scene.occurrences.get(end)else{return Ok((None,true));};
    if a.scope!=b.scope{return Ok((None,true));}
    let mut q=VecDeque::from([start.to_owned()]);let mut seen=BTreeSet::from([start.to_owned()]);
    let mut parent=BTreeMap::<String,(String,Value,Vec<SourceRef>)>::new();
    let mut immediate_geometry=None;
    while let Some(at)=q.pop_front(){
        stop(c)?;for r in index.get(at.as_str()).into_iter().flatten(){
            if !take(work){return Ok((immediate_geometry,false));}
            let other=if r.from==at{&r.to}else{&r.from};
            let Some(t)=scene.occurrences.get(other).filter(|o|o.scope==a.scope)else{continue;};
            if t.id==at||t.source_facts.is_empty(){continue;}
            let stronger=matches!(r.relation,RelationKind::SourcePart|RelationKind::SourceConnection|RelationKind::EventParticipation)||
                observed_relation_meaning(scene,r).is_some_and(|m|!m.cross_scope);
            if !stronger&&(at!=start||other!=end){continue;}
            let Some(w)=super::super::source_structural_evidence_authority::structural_support(scene,r,claim_refs)else{continue;};
            let rs=proof(r.source_facts.iter().chain(&t.source_facts).cloned().collect());
            if !stronger{
                immediate_geometry=Some((rs,json!({"actualOriginalEventRoleContextPathOccurrences":[start,end],"actualOriginalEventRoleContextPathRelations":[r.id],"actualOriginalIndependentStructuralChannelWitnesses":[w],"actualOnlyImmediateProjectedGeometryNotFunctionalContext":true})));continue;
            }
            if !seen.insert(other.clone()){continue;}
            parent.insert(other.clone(),(at.clone(),w,rs));
            if other==end{
                let mut ids=vec![end.to_owned()];let mut steps=vec![];let mut refs=vec![];let mut node=end.to_owned();
                while node!=start{let Some((prev,w,r))=parent.get(&node)else{return Ok((None,false));};steps.push(w.clone());refs.extend(r.clone());ids.push(prev.clone());node=prev.clone();}
                ids.reverse();steps.reverse();let relations=steps.iter().filter_map(|v|v["actualOriginalStructuralEvidenceRelationId"].as_str()).collect::<Vec<_>>();
                return Ok((Some((proof(refs),json!({"actualOriginalEventRoleContextPathOccurrences":ids,"actualOriginalEventRoleContextPathRelations":relations,"actualOriginalIndependentStructuralChannelWitnesses":steps,"actualOnlyImmediateProjectedGeometryNotFunctionalContext":false}))),true));
            }q.push_back(other.clone());
        }
    }Ok((immediate_geometry,true))
}
fn same_or_unresolved_identity(scene:&Scene,a:&str,b:&str,index:&BTreeMap<&str,Vec<&Relation>>)->bool{
    if a==b{return true;}let (Some(x),Some(y))=(scene.occurrences.get(a),scene.occurrences.get(b))else{return true;};
    if x.scope!=y.scope||x.normalized_bounds!=y.normalized_bounds{return false;}
    let links=index.get(a).into_iter().flatten().copied().filter(|r|r.from==b||r.to==b).collect::<Vec<_>>();
    exact_original_observer_projection_alias(x,y,&links).is_some()||unresolved_original_observer_projection_alias(x,y,&links).is_some()
}
fn assignment(scene:&Scene,domains:&[Vec<Candidate>],args:&[Arg],chosen:&[Option<usize>],anchors:&BTreeSet<usize>,constraints:&[Constraint],graph:&super::super::super::source_cross_media_relational_proof::IndependentTargetConstraints,
    index:&BTreeMap<&str,Vec<&Relation>>,claim_refs:&[SourceRef],comparison_cache:&mut BTreeMap<(usize,String,String),Value>,path_cache:&mut BTreeMap<(String,String),Option<(Vec<SourceRef>,Value)>>,work:&mut u64,memory:u64,c:&AtomicBool)
    ->Result<Option<(Assignment,bool)>,String>{
    let mut complete=true;let mut comparisons=vec![];let mut conflict=false;
    let selected=chosen.iter().enumerate().map(|(i,k)|k.and_then(|k|domains[i].get(k))).collect::<Vec<_>>();
    let mut evidence=vec![Vec::<Value>::new();args.len()];let mut support=vec![false;args.len()];let mut support_graph=vec![BTreeSet::<usize>::new();args.len()];let mut role_refs=vec![Vec::<SourceRef>::new();args.len()];
    for(i,v)in selected.iter().enumerate(){if let Some(v)=v{role_refs[i].extend(v.refs.clone());support[i]=anchors.contains(&i);}}
    for(i,q)in constraints.iter().enumerate(){
        stop(c)?;if !take(work){return Ok(None);}
        let(Some(a),Some(b))=(selected[q.a],selected[q.b])else{continue;};if a.id==b.id{continue;}
        let key=(i,a.id.clone(),b.id.clone());
        let mut r=if let Some(v)=comparison_cache.get(&key){v.clone()}else{
            let v=graph.compare(&q.predicate,q.negative,&a.id,&b.id,work,c)?;
            if crate::cognition::engineering::resident_bytes(&v)?.saturating_mul((comparison_cache.len()as u64).saturating_add(1))<=memory/6{comparison_cache.insert(key,v.clone());}v
        };
        r["actualExactOriginalAttributedConstraintAtom"]=q.atom.clone();r["actualOriginalNativeEventArgumentSlots"]=json!([q.a,q.b]);
        complete&=r["actualIndependentTargetConstraintSearchComplete"]==true;conflict|=opposed(&r);
        if supported(&r){support_graph[q.a].insert(q.b);support_graph[q.b].insert(q.a);for slot in [q.a,q.b]{support[slot]=true;evidence[slot].push(r.clone());role_refs[slot].extend(refs(&r));}}
        comparisons.push(r);
    }
    // Preserve opposed assignments, but do not spend extra search on
    // context paths for a candidate already contradicted by a target fact.
    if !conflict{
        for i in 0..selected.len(){let Some(a)=selected[i]else{continue;};if anchors.contains(&i){continue;}
            for (j,b) in selected.iter().enumerate(){let Some(b)=*b else{continue;};if i==j{continue;}stop(c)?;if !take(work){return Ok(None);}
                if same_or_unresolved_identity(scene,&a.id,&b.id,index)&&norm(&args[i].original)!=norm(&args[j].original){support[i]=false;support[j]=false;evidence[i].push(json!({"actualCompetingOriginalNamedRoleAssignments":[i,j],"actualSameOrUnresolvedOriginalProjection":[a.id,b.id],"actualDistinctRoleIdentityNotEstablished":true}));continue;}
                let key=(a.id.clone(),b.id.clone());
                let (p,ok)=if let Some(v)=path_cache.get(&key){(v.clone(),true)}else{let(v,ok)=context_path(scene,&a.id,&b.id,index,claim_refs,work,c)?;if ok{if let Some((_,w))=&v{if crate::cognition::engineering::resident_bytes(w)?.saturating_mul((path_cache.len()as u64).saturating_add(1))<=memory/6{path_cache.insert(key,v.clone());}}else{path_cache.insert(key,None);}}(v,ok)};
                complete&=ok;if let Some((refs,w))=p{support[i]=true;support_graph[i].insert(j);support_graph[j].insert(i);role_refs[i].extend(refs);evidence[i].push(w);}
            }
        }
        // Every additional role has to be rooted in the original binary
        // event context. A disconnected pair of similarly named regions
        // cannot support one another circularly.
        let mut grounded=anchors.clone();let mut queue=VecDeque::from_iter(anchors.iter().copied());
        while let Some(i)=queue.pop_front(){for &j in &support_graph[i]{if grounded.insert(j){queue.push_back(j);}}}
        for (i,supported) in support.iter_mut().enumerate(){*supported&=grounded.contains(&i);}
        // No later supportive path can erase a competing same-region
        // assignment. Anchor role claims remain on their own binary proof.
        for i in 0..selected.len(){if anchors.contains(&i){continue;}if let Some(a)=selected[i]{if selected.iter().enumerate().any(|(j,b)|j!=i&&b.is_some_and(|b|norm(&args[i].original)!=norm(&args[j].original)&&same_or_unresolved_identity(scene,&a.id,&b.id,index))){support[i]=false;}}}
    }
    let bindings=selected.iter().enumerate().map(|(i,v)|Binding{role:i,occurrence:v.map(|v|v.id.clone()),candidate_support:evidence[i].clone(),source_refs:proof(role_refs[i].clone()),supported:support[i]}).collect::<Vec<_>>();
    Ok(Some((Assignment{bindings,comparisons,opposed:conflict},complete)))
}

pub(super) fn solve(scene:&Scene,h:&SemanticHypothesis,meaning:&Value,args:&[Arg],domains:Vec<Vec<Candidate>>,anchors:BTreeSet<usize>,domain_complete:bool,
    index:&BTreeMap<&str,Vec<&Relation>>,blocked:&BTreeSet<String>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<ResultFrame,String>{
    let scope=&scene.occurrences[&h.subjects[0]].scope;
    let constraints=constraints(meaning,args);
    let mut constraint_work=if constraints.is_empty(){0}else{*work/3};*work=work.saturating_sub(constraint_work);
    let graph=super::super::super::source_cross_media_relational_proof::IndependentTargetConstraints::acquire(scene,scope,blocked,&mut constraint_work,memory/5,c)?;
    *work=work.saturating_add(constraint_work);
    let mut order=(0..args.len()).collect::<Vec<_>>();order.sort_by_key(|i|(domains[*i].len().max(1),std::cmp::Reverse(constraints.iter().filter(|q|q.a==*i||q.b==*i).count())));
    let mut option_counts=vec![0usize;order.len()];let mut choice=vec![None;args.len()];let mut level=0usize;
    let mut accepted=Vec::<Assignment>::new();let mut rejected=Vec::<Assignment>::new();let mut pruned=vec![];let mut comparison_cache=BTreeMap::new();let mut path_cache=BTreeMap::new();let mut complete=domain_complete;let mut resident=0u64;let mut compared=0usize;
    if !order.is_empty(){loop{
        stop(c)?;if !take(work){complete=false;break;}
        if level==order.len(){
            let Some((row,ok))=assignment(scene,&domains,args,&choice,&anchors,&constraints,&graph,index,&h.source_facts,&mut comparison_cache,&mut path_cache,work,memory,c)?else{complete=false;break;};
            complete&=ok;compared+=1;let v=json!(row);if !reserve(&v,&mut resident,memory/2)?{complete=false;break;}
            if row.opposed{rejected.push(row);}else{accepted.push(row);}level-=1;continue;
        }
        let role=order[level];let n=domains[role].len().max(1);
        if option_counts[level]>=n{option_counts[level]=0;choice[role]=None;if level==0{break;}level-=1;continue;}
        let i=option_counts[level];option_counts[level]+=1;choice[role]=(!domains[role].is_empty()).then_some(i);
        // Bind the most constrained slots first. An actual independently
        // opposed relation can reject a partial frame before enumerating
        // every unrelated remaining argument combination. Preserve the
        // exact source proof of exclusion for later qualified bindings.
        let mut opposed_branch=None;
        for (j,q) in constraints.iter().enumerate().filter(|(_,q)|q.a==role||q.b==role){
            if !order[..=level].contains(&q.a)||!order[..=level].contains(&q.b){continue;}
            if !take(work){complete=false;break;}
            let (Some(a),Some(b))=(choice[q.a].and_then(|i|domains[q.a].get(i)),choice[q.b].and_then(|i|domains[q.b].get(i)))else{continue;};
            if a.id==b.id{continue;}
            let key=(j,a.id.clone(),b.id.clone());
            let mut r=if let Some(v)=comparison_cache.get(&key){v.clone()}else{
                let v=graph.compare(&q.predicate,q.negative,&a.id,&b.id,work,c)?;
                if crate::cognition::engineering::resident_bytes(&v)?.saturating_mul((comparison_cache.len()as u64).saturating_add(1))<=memory/6{comparison_cache.insert(key,v.clone());}v
            };
            complete&=r["actualIndependentTargetConstraintSearchComplete"]==true;
            if opposed(&r){r["actualExactOriginalAttributedConstraintAtom"]=q.atom.clone();r["actualOriginalNativeEventArgumentSlots"]=json!([q.a,q.b]);opposed_branch=Some(json!({"actualOriginalOpposedPartialFrameArgumentAssignments":order[..=level].iter().map(|slot|json!([slot,choice[*slot].and_then(|i|domains[*slot].get(i)).map(|d|&d.id)])).collect::<Vec<_>>(),"actualOriginalIndependentTargetConstraintOpposition":r,"actualRemainingArgumentCombinationsNotAssumedObserved":true}));break;}
        }
        if let Some(row)=opposed_branch{if !reserve(&row,&mut resident,memory/2)?{complete=false;break;}pruned.push(row);continue;}
        level+=1;
    }}
    let mut out=vec![];let mut all_refs=h.source_facts.clone();let mut extra=0usize;let mut unresolved=0usize;
    let exclusion_refs=proof(pruned.iter().flat_map(|r|refs(&r["actualOriginalIndependentTargetConstraintOpposition"])).chain(rejected.iter().flat_map(|r|r.comparisons.iter().flat_map(refs))).chain(domains.iter().flatten().flat_map(|d|d.refs.clone())).collect());
    for(i,arg) in args.iter().enumerate(){
        let values=accepted.iter().filter_map(|a|a.bindings[i].occurrence.as_deref()).collect::<BTreeSet<_>>();
        let anchored=anchors.contains(&i)&&domains[i].len()==1;
        let qualified=anchored||complete&&!accepted.is_empty()&&values.len()==1&&accepted.iter().all(|r|r.bindings[i].supported&&r.bindings[i].occurrence.is_some());
        let value=if anchored{Some(domains[i][0].id.as_str())}else if qualified{values.first().copied()}else{None};
        let mut source=vec![];if let Some(v)=value{for row in &accepted{if row.bindings[i].occurrence.as_deref()==Some(v){source.extend(row.bindings[i].source_refs.clone());}}if anchored{source.extend(domains[i][0].refs.clone());}}
        if qualified&&!anchored{source.extend(exclusion_refs.clone());}
        let source=proof(source);all_refs.extend(source.clone());
        if !anchored{if qualified{extra+=1;}else{unresolved+=1;}}
        out.push(json!({"actualNativeSourceEventArgumentRole":arg.role,"actualOriginalAttributedArgument":arg.original,"actualOriginalArgumentPolarity":arg.negative,"actualConditionalBoundSourceOccurrence":value,
            "actualCompetingExactOriginalSourceRoleBindings":domains[i].iter().map(|d|json!({"actualSourceOccurrence":d.id,"actualOriginalSourceFactReferences":d.refs,"actualIndependentMeasuredSourceRelationIds":d.relations,"actualOriginalSourceStructuralEvidenceDiversityWitnesses":d.structural_witnesses})).collect::<Vec<_>>(),
            "actualOriginalSourceFactReferences":source,"conditionalBindingQualified":qualified,"actualOriginalLiteralOrVisualRoleUnresolved":!qualified,"actualBindingInvariantAcrossAllRetainedNonopposedAssignments":!anchored&&qualified,"actualOriginalBinaryAnchorRole":anchored}));
    }
    let receipt=json!({"actualOriginalConditionalSourceLinksExcludedByRetainedWorlds":blocked,"actualOriginalNativeWholeFrameRoleDomainCount":args.len(),"actualOriginalExplicitAttributedConstraintAtoms":constraints.iter().map(|q|&q.atom).collect::<Vec<_>>(),"actualOriginalCompleteCandidateFrameAssignmentCount":compared,
        "actualOriginalNonopposedWholeFrameAssignments":accepted,"actualOriginalIndependentlyOpposedWholeFrameAssignments":rejected,"actualOriginalIndependentlyOpposedPartialFrameBranches":pruned,"actualOriginalCandidateDomainAndExcludedBranchSourceReferences":exclusion_refs,"actualOriginalJointFrameBindingSearchCompleted":complete,"actualUnknownTargetRelationNeverTreatedAsNegative":true,"actualOriginalRuleConstraintEvidenceNotPhysicalInterventionOrAction":true});
    // A selected binary anchor remains evidence about its own attributed
    // proposition, not proof of every extra event role. Complete exclusion
    // by independent target opposition blocks the complete event frame.
    Ok(ResultFrame{args:out,refs:proof(all_refs),complete,anchor:anchors.len()==2&&(!accepted.is_empty()||!complete),extra,unresolved,receipt})
}
