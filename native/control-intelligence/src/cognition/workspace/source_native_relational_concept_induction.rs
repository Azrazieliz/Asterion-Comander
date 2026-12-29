//! Learn productive rooted variable-arity original source graph schemas
//! under explicit independent positive and negative native supervision.
//! Edge topology, not a few aggregate counts or a predefined label list,
//! is the model. New arbitrary source concept names are allowed. A match
//! remains conditional source attribution, not physical identity or cause.
use super::*;
use std::collections::VecDeque;

const KEY3:&str="actualNativeRelationalConceptInduction";
const VERSION:&str="asterion.control.native-rooted-relational-concept-induction/1";
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Arc{from:usize,to:usize,predicate:String}
#[derive(Clone,Serialize,Deserialize)]
struct Edge{arc:Arc,relation:String,refs:Vec<SourceRef>,authority:Value}
#[derive(Clone,Serialize,Deserialize)]
struct Context{roles:Vec<String>,edges:Vec<Edge>,scope:Scope,group:String,pin:String,refs:Vec<SourceRef>,same_or_unresolved_projection_pairs:BTreeSet<(usize,usize)>,complete:bool}
#[derive(Clone,Serialize,Deserialize)]
struct GraphClaim{id:String,target:Target,negative:bool,source_claim:String,source_example:String,context:Context,refs:Vec<SourceRef>,roots:BTreeSet<String>,owner_sources:BTreeSet<String>}
#[derive(Clone,Debug,Serialize,Deserialize,Eq,PartialEq,PartialOrd,Ord)]
struct Pattern{variables:usize,arcs:BTreeSet<Arc>}
#[derive(Clone,Serialize,Deserialize)]
struct GraphModel{id:String,target:Target,positive:Option<Pattern>,negative:Option<Pattern>,fit:BTreeSet<String>,held:BTreeSet<String>,excluded_groups:BTreeSet<String>,excluded_pins:BTreeSet<String>,excluded_roots:BTreeSet<String>,quality:Quality,held_positive_contrast_rejections:usize,held_negative_contrast_rejections:usize,held_proof:Vec<Value>}
#[derive(Clone,Serialize,Deserialize)]
struct RetainedGraphModel{active:GraphModel,predecessor:Option<GraphModel>}
#[derive(Clone)]
struct Link{from:String,to:String,predicate:String,relation:String,refs:Vec<SourceRef>,authority:Value}
type Index=BTreeMap<String,Vec<Link>>;
fn charge(w:&mut u64,n:u64)->bool{if *w<n{*w=0;false}else{*w-=n;true}}
fn claim_id(c:&GraphClaim)->String{fingerprint(&(&c.target,c.negative,&c.source_claim,&c.source_example,&c.context,&c.refs,&c.roots,&c.owner_sources))}
fn graph_model_id(m:&GraphModel)->String{fingerprint(&(&m.target,&m.positive,&m.negative,&m.fit,&m.held,&m.excluded_groups,&m.excluded_pins,&m.excluded_roots,&m.quality,m.held_positive_contrast_rejections,m.held_negative_contrast_rejections,&m.held_proof))}
fn ref_root(r:&SourceRef)->&str{source_ref_root(r)}
fn claim_valid(e:&GraphClaim,live:&Live<'_>,owners:&BTreeMap<String,String>,retain:bool)->bool{
 e.id==claim_id(e)&&valid_pin(&e.source_claim)&&valid_pin(&e.source_example)&&valid_pin(&e.context.pin)&&!e.refs.is_empty()&&!e.context.roles.is_empty()&&e.context.refs.iter().all(|r|e.refs.contains(r))&&
 e.roots==roots(&e.refs).union(&e.owner_sources).cloned().collect::<BTreeSet<_>>()&&e.owner_sources.iter().all(|x|owners.get(&e.source_claim)==Some(x))&&e.refs.iter().all(|r|source_ref_shape(r)&&(retain&&!live.current_roots.contains(ref_root(r))||live.valid(r)))&&
 e.context.same_or_unresolved_projection_pairs.iter().all(|(a,b)|a<b&&*b<e.context.roles.len())&&e.context.edges.iter().all(|edge|edge.arc.from<e.context.roles.len()&&edge.arc.to<e.context.roles.len()&&edge.arc.from!=edge.arc.to&&!edge.arc.predicate.is_empty()&&!edge.refs.is_empty()&&edge.refs.iter().all(|r|e.context.refs.contains(r)))
}
fn pattern_valid(p:&Pattern)->bool{
 if p.variables<2||p.arcs.is_empty()||p.arcs.iter().any(|a|a.from>=p.variables||a.to>=p.variables||a.from==a.to||a.predicate.is_empty()){return false;}
 let mut visited=BTreeSet::new();let mut queue=vec![0usize];while let Some(v)=queue.pop(){if !visited.insert(v){continue;}for a in &p.arcs{if a.from==v{queue.push(a.to);}else if a.to==v{queue.push(a.from);}}}visited.len()==p.variables
}
fn replay_held_binding(g:&Context,p:&Pattern,rows:&[Value])->bool{
 if rows.len()!=p.arcs.len(){return false;}let mut bindings=vec![None;p.variables];bindings[0]=Some(0usize);let mut visited=BTreeSet::new();
 for w in rows{
    let Ok(a)=serde_json::from_value::<Arc>(w["actualOriginalLearnedVariableArc"].clone())else{return false;};if !p.arcs.contains(&a)||!visited.insert(a.clone()){return false;}
    let(Some(x),Some(y))=(w["actualSourceOccurrenceIds"][0].as_str(),w["actualSourceOccurrenceIds"][1].as_str())else{return false;};let(Some(i),Some(j))=(g.roles.iter().position(|v|v==x),g.roles.iter().position(|v|v==y))else{return false;};
    if bindings[a.from].is_some_and(|v|v!=i)||bindings[a.to].is_some_and(|v|v!=j){return false;}bindings[a.from]=Some(i);bindings[a.to]=Some(j);
 }
 let Some(bind)=bindings.into_iter().collect::<Option<Vec<_>>>()else{return false;};
 if bind.iter().enumerate().any(|(i,a)|bind.iter().skip(i+1).any(|b|g.same_or_unresolved_projection_pairs.contains(&((*a).min(*b),(*a).max(*b))))){return false;}
 witness(g,p,&bind).is_some_and(|expected|expected.iter().all(|w|rows.contains(w)))
}
fn validate_held_proof(m:&GraphModel,held:&[&GraphClaim])->bool{
 let mut quality=Quality::default();let(mut pos,mut neg)=(0usize,0usize);let mut seen=BTreeSet::new();
 for r in &m.held_proof{
    let Some(id)=r["actualOriginalHeldGraphClaimId"].as_str()else{return false;};if !seen.insert(id){return false;}let Some(e)=held.iter().find(|e|e.id==id)else{return false;};
    if r["actualExplicitOriginalNegativeSourceClaim"]!=e.negative||r["actualIndependentOriginalGraphContextDigest"]!=fingerprint(&e.context)||r["actualOriginalHeldStructuralGraphCompleteWithinGrant"]!=e.context.complete{return false;}
    let verify=|pattern:Option<&Pattern>,state:&Value,witnesses:&Value|->Option<bool>{
        let rows=witnesses.as_array()?;
        match (pattern,state.as_str()?) {
            (None,"no-pattern-for-this-polarity") if rows.is_empty()=>Some(false),
            (Some(p),"matched-original-structural-graph") if replay_held_binding(&e.context,p,rows)=>Some(true),
            (Some(_),"complete-admitted-graph-no-match") if e.context.complete&&rows.is_empty()=>Some(false),
            (Some(_),"original-structural-match-unresolved") if rows.is_empty()=>None,
            _=>None
        }
    };
    let p=verify(m.positive.as_ref(),&r["actualOriginalHeldPositivePatternMatchState"],&r["actualOriginalHeldPositivePatternWitnesses"]);
    let n=verify(m.negative.as_ref(),&r["actualOriginalHeldNegativePatternMatchState"],&r["actualOriginalHeldNegativePatternWitnesses"]);
    // Only the explicit unknown state is allowed to be unqualified.
    if p.is_none()&&(r["actualOriginalHeldPositivePatternMatchState"]!="original-structural-match-unresolved"||r["actualOriginalHeldPositivePatternWitnesses"].as_array().is_none_or(|a|!a.is_empty()))||n.is_none()&&(r["actualOriginalHeldNegativePatternMatchState"]!="original-structural-match-unresolved"||r["actualOriginalHeldNegativePatternWitnesses"].as_array().is_none_or(|a|!a.is_empty())){return false;}
    let sign=match(p,n){(Some(true),Some(false))=>Sign::Positive,(Some(false),Some(true))=>Sign::Negative,_=>Sign::Unknown};
    if r["actualConditionalLearnedSourceRolePolarity"]!=match sign{Sign::Positive=>"positive",Sign::Negative=>"negative",Sign::Unknown=>"unknown"}{return false;}
    if e.negative{quality.actual_negative+=1;}else{quality.actual_positive+=1;}
    match(sign,e.negative){(Sign::Positive,false)=>quality.accepted_positive+=1,(Sign::Negative,true)=>quality.accepted_negative+=1,(Sign::Positive,true)=>quality.incorrect_positive+=1,(Sign::Negative,false)=>quality.incorrect_negative+=1,(Sign::Unknown,_)=>quality.unresolved+=1}
    if !e.negative&&m.negative.is_some()&&n==Some(false)&&e.context.complete{pos+=1;}if e.negative&&m.positive.is_some()&&p==Some(false)&&e.context.complete{neg+=1;}
 }
 seen.len()==held.len()&&json!(quality)==json!(m.quality)&&pos==m.held_positive_contrast_rejections&&neg==m.held_negative_contrast_rejections
}
fn independent(a:&GraphClaim,b:&GraphClaim)->bool{a.context.group!=b.context.group&&a.context.pin!=b.context.pin&&a.roots.is_disjoint(&b.roots)}
fn model_valid(m:&GraphModel,rows:&[GraphClaim])->bool{
 let fit=rows.iter().filter(|e|m.fit.contains(&e.id)).collect::<Vec<_>>();let held=rows.iter().filter(|e|m.held.contains(&e.id)).collect::<Vec<_>>();
 m.id==graph_model_id(m)&&(m.positive.is_some()||m.negative.is_some())&&m.positive.as_ref().is_none_or(pattern_valid)&&m.negative.as_ref().is_none_or(pattern_valid)&&fit.len()==m.fit.len()&&held.len()==m.held.len()&&qualified_quality(&m.quality,m.held_positive_contrast_rejections,m.held_negative_contrast_rejections)&&m.held_proof.len()==held.len()&&fit.iter().chain(&held).all(|e|e.target==m.target)&&validate_held_proof(m,&held)&&
 fit.iter().all(|a|held.iter().all(|b|independent(a,b))&&!m.excluded_groups.contains(&a.context.group)&&!m.excluded_pins.contains(&a.context.pin)&&m.excluded_roots.is_disjoint(&a.roots))&&held.iter().all(|b|m.excluded_groups.contains(&b.context.group)&&m.excluded_pins.contains(&b.context.pin)&&b.roots.is_subset(&m.excluded_roots))
}

fn source_links(scene:&Scene,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Index,bool),String>{
 let mut out=Index::new();let mut complete=true;let mut size=0u64;
 // Hierarchical and connection constraints retain actual graph topology.
 // Dense generic positional relations are not learned as if they were
 // semantic part/functional edges. Qualified observer predicates may
 // contribute previously unavailable relation families.
 for r in scene.relations.values().filter(|r|matches!(r.relation,RelationKind::SourceConnection|RelationKind::SourcePart|RelationKind::Contains|RelationKind::EventParticipation)||r.status==Status::Conditional&&observed_relation_meaning(scene,r).is_some_and(|m|!m.cross_scope)){
    stop(c)?;if !charge(work,1){complete=false;break;}if r.source_facts.is_empty(){continue;}
    let(Some(a),Some(b))=(scene.occurrences.get(&r.from),scene.occurrences.get(&r.to))else{continue;};
    if a.id==b.id||a.scope!=b.scope||a.source_root!=b.source_root||a.normalized_bounds.is_none()||b.normalized_bounds.is_none(){continue;}
    let mut forms=vec![];
    if r.relation==RelationKind::SourceConnection{
        if let Some((direct,refs,authority))=source_native_topological_roles::original_connector_support(scene,r){
            if direct{forms.push((a.id.clone(),b.id.clone(),"original-directed-source-connection".to_owned(),refs,authority));}
            else{forms.push((a.id.clone(),b.id.clone(),"original-source-connection-direction-unresolved".to_owned(),refs.clone(),authority.clone()));forms.push((b.id.clone(),a.id.clone(),"original-source-connection-direction-unresolved".to_owned(),refs,authority));}
        }
    }else if let Some(m)=observed_relation_meaning(scene,r).filter(|m|!m.cross_scope){
        let w=json!({"actualOriginalSourceRelationId":r.id,"actualQualifiedOriginalObserverRelation":m.predicate,"actualOriginalObserverAttributesDigest":fingerprint(&r.source_attributes)});
        forms.push((a.id.clone(),b.id.clone(),m.predicate.into(),r.source_facts.clone(),w.clone()));if m.symmetric{forms.push((b.id.clone(),a.id.clone(),m.inverse.into(),r.source_facts.clone(),w));}
    }else if let Some(authority)=source_unified_scene_reasoning::structural_role_context_authority(scene,r){
        let pred=match r.relation{RelationKind::SourcePart=>"original-source-depicted-part",RelationKind::Contains=>"original-source-projected-containment",RelationKind::EventParticipation=>"original-source-role-participation",_=>continue};
        forms.push((a.id.clone(),b.id.clone(),pred.into(),r.source_facts.clone(),authority));
    }
    for(from,to,predicate,mut refs,authority)in forms{
        refs.extend(a.source_facts.clone());refs.extend(b.source_facts.clone());let refs=proof(refs);
        let edge=Link{from:from.clone(),to:to.clone(),predicate,relation:r.id.clone(),refs,authority};
        let cost=crate::cognition::engineering::resident_bytes(&json!([&edge.from,&edge.to,&edge.predicate,&edge.relation,&edge.refs,&edge.authority]))?.saturating_mul(4);
        if size.saturating_add(cost)>memory{complete=false;continue;}size+=cost;
        out.entry(from).or_default().push(edge.clone());out.entry(to).or_default().push(edge);
    }
 }Ok((out,complete))
}
fn context(scene:&Scene,p:&source_native_composition_features::Profile,index:&Index,complete_index:bool,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<Context>,String>{
 let Some(root)=scene.occurrences.get(&p.id)else{return Ok(None);};if root.source_facts.is_empty(){return Ok(None);}
 let mut roles=vec![p.id.clone()];let mut keys=BTreeMap::<String,usize>::from([(p.id.clone(),0)]);let mut queue=VecDeque::from([p.id.clone()]);let mut seen=BTreeSet::<(String,String,String,String)>::new();let mut edges=vec![];let mut refs=root.source_facts.clone();let mut resident=0u64;let mut complete=complete_index&&scene.deferred_relation_count==0&&scene.admission["actualNativeObservedSourceRoleContextAdmission"]["actualResourceDeferredOriginalRoleContextUnits"].as_u64()==Some(0);
 'walk:while let Some(id)=queue.pop_front(){stop(c)?;if !charge(work,1){complete=false;break;}
    for l in index.get(&id).into_iter().flatten(){if !charge(work,1){complete=false;break 'walk;}if !seen.insert((l.from.clone(),l.to.clone(),l.predicate.clone(),l.relation.clone())){continue;}
        let cost=crate::cognition::engineering::resident_bytes(&json!([&l.from,&l.to,&l.predicate,&l.relation,&l.refs,&l.authority]))?.saturating_mul(2);if resident.saturating_add(cost)>memory{complete=false;continue;}resident+=cost;
        for v in [&l.from,&l.to]{if !keys.contains_key(v){keys.insert(v.clone(),roles.len());roles.push(v.clone());queue.push_back(v.clone());}}
        let arc=Arc{from:keys[&l.from],to:keys[&l.to],predicate:l.predicate.clone()};refs.extend(l.refs.clone());edges.push(Edge{arc,relation:l.relation.clone(),refs:l.refs.clone(),authority:l.authority.clone()});
    }
 }
 // Prevent several exact aliases of one original projected occurrence
 // from satisfying distinct learned graph variables. An unresolved
 // exactly coincident projection remains an unresolved graph inventory.
 let mut buckets=BTreeMap::<String,Vec<usize>>::new();for(i,id)in roles.iter().enumerate(){if let Some(o)=scene.occurrences.get(id){if let Some(b)=o.normalized_bounds{buckets.entry(fingerprint(&b)).or_default().push(i);}}}
 let mut aliases=BTreeSet::<(usize,usize)>::new();for bucket in buckets.into_values(){for(i,a)in bucket.iter().enumerate(){for b in bucket.iter().skip(i+1){stop(c)?;if !charge(work,1){complete=false;break;}let x=&scene.occurrences[&roles[*a]];let y=&scene.occurrences[&roles[*b]];
    let rels=index.get(&x.id).into_iter().flatten().filter(|e|(e.from==x.id&&e.to==y.id)||(e.from==y.id&&e.to==x.id)).filter_map(|e|scene.relations.get(&e.relation)).collect::<Vec<_>>();
    if let Some((r,_))=source_unified_scene_reasoning::exact_original_observer_projection_alias(x,y,&rels){aliases.insert((*a,*b));refs.extend(r);}
    else if source_unified_scene_reasoning::unresolved_original_observer_projection_alias(x,y,&rels).is_some(){aliases.insert((*a,*b));complete=false;}
 }}}
 if edges.is_empty()&&!complete{return Ok(None);}Ok(Some(Context{roles,edges,scope:p.scope.clone(),group:p.group.clone(),pin:p.pin.clone(),refs:proof(refs),same_or_unresolved_projection_pairs:aliases,complete}))
}

#[derive(Clone)]
enum Match{Witness(Vec<usize>),Absent,Unknown}
/// Exact injective rooted conjunctive graph binding. Unknown graph
/// admission or search exhaustion is never converted into absence.
fn matching(g:&Context,p:&Pattern,work:&mut u64,c:&AtomicBool)->Result<Match,String>{
 if !pattern_valid(p)||g.roles.is_empty(){return Ok(Match::Unknown);}if p.variables>g.roles.len(){return Ok(if g.complete{Match::Absent}else{Match::Unknown});}
 let mut posts=BTreeMap::<(String,usize,bool),BTreeSet<usize>>::new();for e in &g.edges{if !charge(work,1){return Ok(Match::Unknown);}posts.entry((e.arc.predicate.clone(),e.arc.from,true)).or_default().insert(e.arc.to);posts.entry((e.arc.predicate.clone(),e.arc.to,false)).or_default().insert(e.arc.from);}
 let mut initial=vec![None;p.variables];initial[0]=Some(0usize);let mut stack=vec![initial];let pending_variable_cells=(*work).saturating_mul(8).max(p.variables as u64);
 while let Some(binding)=stack.pop(){stop(c)?;if !charge(work,1){return Ok(Match::Unknown);}
    if binding.iter().all(Option::is_some){return Ok(Match::Witness(binding.into_iter().flatten().collect()));}
    let mut best:Option<(usize,BTreeSet<usize>)>=None;let used=binding.iter().flatten().copied().collect::<BTreeSet<_>>();
    for v in(0..p.variables).filter(|i|binding[*i].is_none()){
        let mut domain:Option<BTreeSet<usize>>=None;
        for a in &p.arcs{let(post,dir)=if a.from==v{(binding[a.to],false)}else if a.to==v{(binding[a.from],true)}else{(None,false)};if let Some(post)=post{
            let possible=posts.get(&(a.predicate.clone(),post,dir)).cloned().unwrap_or_default();domain=Some(match domain{Some(d)=>d.intersection(&possible).copied().collect(),None=>possible});
        }}
        let Some(mut d)=domain else{continue;};d.retain(|i|!used.contains(i));if best.as_ref().is_none_or(|(_,old)|d.len()<old.len()){best=Some((v,d));}
    }
    let Some((v,d))=best else{return Ok(Match::Unknown);};
    for candidate in d{if !charge(work,1){return Ok(Match::Unknown);}if used.iter().any(|i|g.same_or_unresolved_projection_pairs.contains(&(candidate.min(*i),candidate.max(*i)))){continue;}if ((stack.len()+1)as u64).saturating_mul(p.variables as u64)>pending_variable_cells{return Ok(Match::Unknown);}let mut next=binding.clone();next[v]=Some(candidate);
        if p.arcs.iter().all(|a|match(next[a.from],next[a.to]){(Some(x),Some(y))=>posts.get(&(a.predicate.clone(),x,true)).is_some_and(|v|v.contains(&y)),_=>true}){stack.push(next);}
    }
 }
 Ok(if g.complete{Match::Absent}else{Match::Unknown})
}
fn witness(g:&Context,p:&Pattern,roles:&[usize])->Option<Vec<Value>>{
 if roles.len()!=p.variables||roles.first()!=Some(&0)||roles.iter().copied().collect::<BTreeSet<_>>().len()!=roles.len()||roles.iter().any(|i|*i>=g.roles.len()){return None;}
 let mut rows=vec![];for a in &p.arcs{let e=g.edges.iter().find(|e|e.arc.from==roles[a.from]&&e.arc.to==roles[a.to]&&e.arc.predicate==a.predicate)?;
    rows.push(json!({"actualOriginalLearnedVariableArc":a,"actualSourceOccurrenceIds":[g.roles[e.arc.from],g.roles[e.arc.to]],"actualOriginalSourceRelationId":e.relation,"actualOriginalSourceStructuralAuthority":e.authority,"actualOriginalSourceFactReferences":e.refs}));
 }Some(rows)
}
fn select_pattern(fit:&[&GraphClaim],fit_groups:&BTreeMap<String,usize>,negative:bool,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<Pattern>,String>{
 // Enumerate connected variable graphs grown from an actual positive or
 // negative fit occurrence. Cycles, branching and reused variables are
 // productive; no predeclared motif inventory or fixed arity is used.
 let candidates=fit.iter().copied().filter(|r|r.negative==negative).collect::<Vec<_>>();
 let mut best:Option<(usize,Pattern)>=None;let mut evaluated=BTreeMap::<Pattern,(usize,bool,bool)>::new();let expected=fit.iter().filter(|r|r.negative==negative).filter_map(|r|fit_groups.get(&r.id)).collect::<BTreeSet<_>>().len();let mut resident=0u64;
 for anchor in candidates{let g=&anchor.context;let mut agenda=VecDeque::from([(vec![0usize],Pattern{variables:1,arcs:BTreeSet::new()})]);let mut expansions=BTreeSet::new();
    while let Some((binding,p))=agenda.pop_front(){stop(c)?;if !charge(work,1){return Ok(best.map(|x|x.1));}
        let(mut accepted,mut incorrect,mut unknown)=(0usize,false,false);
        if !p.arcs.is_empty(){
            if let Some(q)=evaluated.get(&p){(accepted,incorrect,unknown)=*q;}else{
                let mut groups=BTreeSet::new();for e in fit{match matching(&e.context,&p,work,c)?{Match::Witness(_) if e.negative==negative=>{if let Some(g)=fit_groups.get(&e.id){groups.insert(*g);}},Match::Witness(_)=>{incorrect=true;break;},Match::Unknown=>unknown=true,Match::Absent=>{}}}
                accepted=groups.len();evaluated.insert(p.clone(),(accepted,incorrect,unknown));
            }
            if !incorrect&&!unknown&&accepted>0&&best.as_ref().is_none_or(|(n,b)|accepted>*n||accepted==*n&&(p.arcs.len(),p.variables)<(b.arcs.len(),b.variables)){best=Some((accepted,p.clone()));}
            if !incorrect&&!unknown&&accepted==expected{return Ok(Some(p));}
        }
        // A larger conjunction cannot recover a missed fit member,
        // but may distinguish an explicit opposite example that
        // previously matched. Continue only while potentially useful.
        if !p.arcs.is_empty()&&!incorrect&&!unknown&&accepted==0{continue;}
        for e in &g.edges{if !charge(work,1){return Ok(best.map(|x|x.1));}
            let x=binding.iter().position(|v|*v==e.arc.from);let y=binding.iter().position(|v|*v==e.arc.to);if x.is_none()&&y.is_none(){continue;}
            let mut bind=binding.clone();let (x,y)=(x.unwrap_or_else(||{bind.push(e.arc.from);bind.len()-1}),y.unwrap_or_else(||{bind.push(e.arc.to);bind.len()-1}));
            let mut p=p.clone();p.variables=bind.len();if !p.arcs.insert(Arc{from:x,to:y,predicate:e.arc.predicate.clone()}){continue;}
            if !expansions.insert(fingerprint(&(&bind,&p))){continue;}let size=crate::cognition::engineering::resident_bytes(&json!([&bind,&p]))?.saturating_mul(2);if resident.saturating_add(size)>memory{continue;}resident+=size;agenda.push_back((bind,p));
        }
    }
 }
 Ok(best.map(|x|x.1))
}

struct Cohort<'a>{members:Vec<&'a GraphClaim>,groups:BTreeSet<String>,pins:BTreeSet<String>,roots:BTreeSet<String>}
fn cohorts<'a>(rows:&'a[GraphClaim],target:&Target)->Vec<Cohort<'a>>{
 let mut rows=rows.iter().filter(|e|&e.target==target).collect::<Vec<_>>();
 let contradicted=rows.iter().filter(|a|rows.iter().any(|b|a.context.pin==b.context.pin&&a.context.roles.first()==b.context.roles.first()&&a.negative!=b.negative)).map(|a|(a.context.pin.clone(),a.context.roles.first().cloned())).collect::<BTreeSet<_>>();
 rows.retain(|a|!contradicted.contains(&(a.context.pin.clone(),a.context.roles.first().cloned())));rows.sort_by_key(|r|r.id.clone());
 let mut out=Vec::<Cohort>::new();
 for r in rows{let mut g=Cohort{members:vec![r],groups:BTreeSet::from([r.context.group.clone()]),pins:BTreeSet::from([r.context.pin.clone()]),roots:r.roots.clone()};let mut i=0;
    while i<out.len(){if !g.groups.is_disjoint(&out[i].groups)||!g.pins.is_disjoint(&out[i].pins)||!g.roots.is_disjoint(&out[i].roots){let x=out.remove(i);g.members.extend(x.members);g.groups.extend(x.groups);g.pins.extend(x.pins);g.roots.extend(x.roots);i=0;}else{i+=1;}}
    let mut keys=BTreeSet::new();g.members.sort_by_key(|e|e.id.clone());g.members.retain(|e|keys.insert((e.context.pin.clone(),e.context.roles.first().cloned(),e.negative)));out.push(g);
 }
 out.sort_by_key(|g|g.members[0].id.clone());out
}
fn allowed_group(g:&Cohort,m:&GraphModel)->bool{g.groups.is_disjoint(&m.excluded_groups)&&g.pins.is_disjoint(&m.excluded_pins)&&g.roots.is_disjoint(&m.excluded_roots)}
fn seen_group(g:&Cohort,m:&GraphModel)->bool{g.members.iter().any(|e|m.fit.contains(&e.id)||m.held.contains(&e.id))}
fn held_partition(groups:&[Cohort],old:Option<&GraphModel>)->Option<BTreeSet<usize>>{
 let known=groups.iter().filter(|g|old.is_some_and(|m|seen_group(g,m))).collect::<Vec<_>>();
 let fresh=groups.iter().enumerate().filter(|(_,g)|old.is_none_or(|m|allowed_group(g,m))&&known.iter().all(|k|k.groups.is_disjoint(&g.groups)&&k.pins.is_disjoint(&g.pins)&&k.roots.is_disjoint(&g.roots))).map(|(i,_)|i).collect::<Vec<_>>();
 let fit_ok=|held:&BTreeSet<usize>,sign:bool|groups.iter().enumerate().any(|(i,g)|!held.contains(&i)&&old.is_none_or(|m|allowed_group(g,m))&&g.members.iter().any(|e|e.negative==sign));
 let mut held=None;
 'partition:for i in &fresh{if !groups[*i].members.iter().any(|e|!e.negative){continue;}for j in fresh.iter().rev(){if i==j||!groups[*j].members.iter().any(|e|e.negative){continue;}let proposed=BTreeSet::from([*i,*j]);if fit_ok(&proposed,false)&&fit_ok(&proposed,true){held=Some(proposed);break 'partition;}}}
 let mut held=held?;
 for sign in [false,true]{let want=(fresh.iter().filter(|i|groups[**i].members.iter().any(|e|e.negative==sign)).count()/3).max(1);
    for i in &fresh{if held.iter().filter(|i|groups[**i].members.iter().any(|e|e.negative==sign)).count()>=want{break;}if held.contains(i)||!groups[*i].members.iter().any(|e|e.negative==sign){continue;}let mut p=held.clone();p.insert(*i);if fit_ok(&p,false)&&fit_ok(&p,true){held=p;}}
 }Some(held)
}
fn graph_result(g:&Context,positive:Option<&Pattern>,negative:Option<&Pattern>,work:&mut u64,c:&AtomicBool)->Result<(Sign,Match,Match),String>{
 let p=match positive{Some(v)=>matching(g,v,work,c)?,None=>Match::Absent};let n=match negative{Some(v)=>matching(g,v,work,c)?,None=>Match::Absent};
 let sign=match (&p,&n){(Match::Witness(_),Match::Absent)=>Sign::Positive,(Match::Absent,Match::Witness(_))=>Sign::Negative,_=>Sign::Unknown};
 Ok((sign,p,n))
}
fn match_state(pattern:Option<&Pattern>,v:&Match)->&'static str{if pattern.is_none(){return "no-pattern-for-this-polarity";}match v{Match::Witness(_)=>"matched-original-structural-graph",Match::Absent=>"complete-admitted-graph-no-match",Match::Unknown=>"original-structural-match-unresolved"}}
fn qualified_quality(q:&Quality,pos_contrast:usize,neg_contrast:usize)->bool{
 q.actual_positive>0&&q.actual_negative>0&&no_error(q)&&(q.accepted_positive>0&&neg_contrast>0||q.accepted_negative>0&&pos_contrast>0)
}
fn assess_patterns(positive:Option<&Pattern>,negative:Option<&Pattern>,held:&[&GraphClaim],work:&mut u64,c:&AtomicBool)->Result<(Quality,usize,usize,Vec<Value>),String>{
 let mut q=Quality::default();let(mut pos_contrast,mut neg_contrast)=(0usize,0usize);let mut receipts=vec![];
 for e in held{stop(c)?;let(sign,p,n)=graph_result(&e.context,positive,negative,work,c)?;
    if e.negative{q.actual_negative+=1;}else{q.actual_positive+=1;}
    match (sign,e.negative){(Sign::Positive,false)=>q.accepted_positive+=1,(Sign::Negative,true)=>q.accepted_negative+=1,(Sign::Positive,true)=>q.incorrect_positive+=1,(Sign::Negative,false)=>q.incorrect_negative+=1,(Sign::Unknown,_)=>q.unresolved+=1}
    if !e.negative&&negative.is_some()&&matches!(&n,Match::Absent)&&e.context.complete{pos_contrast+=1;}
    if e.negative&&positive.is_some()&&matches!(&p,Match::Absent)&&e.context.complete{neg_contrast+=1;}
    let binding=|m:&Match,pattern:Option<&Pattern>|if let(Match::Witness(bind),Some(pattern))=(m,pattern){witness(&e.context,pattern,bind).unwrap_or_default()}else{vec![]};
    receipts.push(json!({"actualOriginalHeldGraphClaimId":e.id,"actualExplicitOriginalNegativeSourceClaim":e.negative,"actualConditionalLearnedSourceRolePolarity":match sign{Sign::Positive=>"positive",Sign::Negative=>"negative",Sign::Unknown=>"unknown"},"actualIndependentOriginalGraphContextDigest":fingerprint(&e.context),"actualOriginalHeldPositivePatternMatchState":match_state(positive,&p),"actualOriginalHeldNegativePatternMatchState":match_state(negative,&n),"actualOriginalHeldPositivePatternWitnesses":binding(&p,positive),"actualOriginalHeldNegativePatternWitnesses":binding(&n,negative),"actualOriginalHeldStructuralGraphCompleteWithinGrant":e.context.complete}));
 }Ok((q,pos_contrast,neg_contrast,receipts))
}
fn quality_better(new:&Quality,old:&Quality)->bool{no_error(new)&&new.accepted_positive>=old.accepted_positive&&new.accepted_negative>=old.accepted_negative&&new.accepted_positive+new.accepted_negative>old.accepted_positive+old.accepted_negative}
fn pattern_cost(m:&GraphModel)->usize{m.positive.iter().chain(&m.negative).map(|p|p.variables+p.arcs.len()).sum()}
fn candidate(rows:&[GraphClaim],target:&Target,old:Option<&GraphModel>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<(GraphModel,Value)>,String>{
 let groups=cohorts(rows,target);let Some(held_ids)=held_partition(&groups,old)else{return Ok(None);};
 let mut fit=vec![];let mut held=vec![];let mut fit_groups=BTreeMap::new();let(mut excluded_groups,mut excluded_pins,mut excluded_roots)=(BTreeSet::new(),BTreeSet::new(),BTreeSet::new());
 if let Some(old)=old{excluded_groups=old.excluded_groups.clone();excluded_pins=old.excluded_pins.clone();excluded_roots=old.excluded_roots.clone();}
 for (i,g) in groups.iter().enumerate(){if held_ids.contains(&i){held.extend(g.members.iter().copied());excluded_groups.extend(g.groups.clone());excluded_pins.extend(g.pins.clone());excluded_roots.extend(g.roots.clone());}else if old.is_none_or(|m|allowed_group(g,m)){for e in &g.members{fit_groups.insert(e.id.clone(),i);fit.push(*e);}}}
 if fit.is_empty()||held.is_empty(){return Ok(None);}
 // Reserve independent held evaluation work before fitting either sign.
 let mut evaluation_work=*work/3;*work=work.saturating_sub(evaluation_work);
 let mut positive_work=*work/2;*work=work.saturating_sub(positive_work);let positive=select_pattern(&fit,&fit_groups,false,&mut positive_work,memory/3,c)?;*work=work.saturating_add(positive_work);
 let negative=select_pattern(&fit,&fit_groups,true,work,memory/3,c)?;*work=work.saturating_add(evaluation_work);evaluation_work=*work;*work=0;
 if positive.is_none()&&negative.is_none(){*work=evaluation_work;return Ok(None);}
 let (quality,pcontrast,ncontrast,held_proof)=assess_patterns(positive.as_ref(),negative.as_ref(),&held,&mut evaluation_work,c)?;
 if !qualified_quality(&quality,pcontrast,ncontrast){*work=evaluation_work;return Ok(None);}
 let mut model=GraphModel{id:String::new(),target:target.clone(),positive,negative,fit:fit.iter().map(|e|e.id.clone()).collect(),held:held.iter().map(|e|e.id.clone()).collect(),excluded_groups,excluded_pins,excluded_roots,quality,held_positive_contrast_rejections:pcontrast,held_negative_contrast_rejections:ncontrast,held_proof};
 model.id=graph_model_id(&model);if !model_valid(&model,rows){*work=evaluation_work;return Ok(None);}
 if let Some(old)=old{
    let (previous,_,_,_)=assess_patterns(old.positive.as_ref(),old.negative.as_ref(),&held,&mut evaluation_work,c)?;
    let retained=rows.iter().filter(|e|old.held.contains(&e.id)).collect::<Vec<_>>();
    let (regression,p,n,_)=assess_patterns(model.positive.as_ref(),model.negative.as_ref(),&retained,&mut evaluation_work,c)?;
    if !qualified_quality(&regression,p,n)||regression.accepted_positive<old.quality.accepted_positive||regression.accepted_negative<old.quality.accepted_negative||(!quality_better(&model.quality,&previous)&&!(no_error(&model.quality)&&model.quality.accepted_positive==previous.accepted_positive&&model.quality.accepted_negative==previous.accepted_negative&&pattern_cost(&model)<pattern_cost(old))){*work=evaluation_work;return Ok(None);}
 }
 *work=evaluation_work;
 let receipt=json!({"actualNativeRelationalConceptModelId":model.id,"actualOriginalTypedSourceRoleConceptTarget":model.target,"actualOriginalSourceStructuralPositivePattern":model.positive,"actualOriginalSourceStructuralNegativePattern":model.negative,"actualIndependentOriginalGraphFitClaimIds":model.fit,"actualIndependentOriginalGraphHeldClaimIds":model.held,"actualOriginalSourceGraphHeldQuality":model.quality,"actualHeldPositiveContrastRejections":pcontrast,"actualHeldNegativeContrastRejections":ncontrast,"actualOriginalIndependentHeldGraphProofs":model.held_proof,"actualWholeOriginalSourceGroupsHeldBeforePatternSearch":true,"actualOriginalSourceGraphConjunctionNotFixedClassOrFeatureCount":true,"physicalWorldClassEstablished":false});
 Ok(Some((model,receipt)))
}

fn current_independent(g:&Context,e:&GraphClaim)->bool{g.group!=e.context.group&&g.pin!=e.context.pin&&roots(&g.refs).is_disjoint(&e.roots)}
pub(super) fn analyze(scene:&mut Scene,s:&Interaction,live:&Live<'_>,examples:&[Example],profiles:&BTreeMap<String,source_native_composition_features::Profile>,mut work:u64,memory:u64,c:&AtomicBool)->Result<Value,String>{
 let prior=&s.discourse[KEY][KEY2][KEY3];let owners=owner_claims(s,true);let active_owners=owner_claims(s,false);let mut rows=vec![];let mut seen=BTreeSet::new();let mut bytes=0u64;let mut deferred=0usize;
 for x in prior["actualOriginalRelationalConceptGraphExperience"].as_array().into_iter().flatten(){let Ok(e)=serde_json::from_value::<GraphClaim>(x.clone())else{continue;};if !claim_valid(&e,live,&owners,true)||!seen.insert(e.id.clone()){continue;}let cost=crate::cognition::engineering::resident_bytes(x)?.saturating_mul(2);if bytes.saturating_add(cost)>memory/3{return Ok(json!({"schema":VERSION,"state":"resource-deferred-preserve-retained-relational-models"}));}bytes+=cost;rows.push(e);}
 let mut retained=BTreeMap::<Target,RetainedGraphModel>::new();for v in prior["actualRetainedRootedRelationalConceptModels"].as_array().into_iter().flatten(){let Ok(mut r)=serde_json::from_value::<RetainedGraphModel>(v.clone())else{continue;};if !model_valid(&r.active,&rows){let Some(m)=r.predecessor.take().filter(|m|model_valid(m,&rows))else{continue;};r.active=m;}if r.predecessor.as_ref().is_some_and(|m|!model_valid(m,&rows)){r.predecessor=None;}retained.insert(r.active.target.clone(),r);}
 let relevant=examples.iter().filter(|e|e.target.kind=="property"&&e.visual.roles.len()==1&&valid(e,live,&active_owners,false)).collect::<Vec<_>>();
 if relevant.is_empty()&&retained.is_empty(){return Ok(Value::Null);}
 let mut graph_work=work/3;work=work.saturating_sub(graph_work);let(index,index_complete)=source_links(scene,&mut graph_work,memory/4,c)?;let mut contexts=BTreeMap::<String,Context>::new();let mut context_bytes=0u64;
 for e in &relevant{stop(c)?;let id=&e.visual.roles[0];if !contexts.contains_key(id){if let Some(p)=profiles.get(id){if let Some(g)=context(scene,p,&index,index_complete,&mut graph_work,memory/15,c)?{let cost=crate::cognition::engineering::resident_bytes(&json!(g))?.saturating_mul(2);if context_bytes.saturating_add(cost)<=memory/4{context_bytes+=cost;contexts.insert(id.clone(),g);}else{deferred+=1;}}}}
    let Some(g)=contexts.get(id)else{continue;};let refs=proof(e.refs.iter().chain(&g.refs).cloned().collect());let roots=roots(&refs).union(&e.owner_sources).cloned().collect();
    let mut claim=GraphClaim{id:String::new(),target:e.target.clone(),negative:e.negative,source_claim:e.source_claim.clone(),source_example:e.id.clone(),context:g.clone(),refs,roots,owner_sources:e.owner_sources.clone()};claim.id=claim_id(&claim);
    if !claim_valid(&claim,live,&active_owners,false)||!seen.insert(claim.id.clone()){continue;}let cost=crate::cognition::engineering::resident_bytes(&json!(claim))?.saturating_mul(2);if bytes.saturating_add(cost)>memory/3{deferred+=1;continue;}bytes+=cost;rows.push(claim);
 }
 work=work.saturating_add(graph_work);let active=rows.iter().filter(|e|claim_valid(e,live,&active_owners,false)).cloned().collect::<Vec<_>>();let active_ids=active.iter().map(|e|e.id.clone()).collect::<BTreeSet<_>>();
 let mut attempted=prior["actualComparedRootedRelationalSourceCohorts"].as_object().cloned().unwrap_or_default();let mut selections=vec![];let reserved_application=work/2;work=work.saturating_sub(reserved_application);
 for target in active.iter().map(|e|e.target.clone()).collect::<BTreeSet<_>>(){stop(c)?;if work==0{deferred+=1;break;}
    let old=retained.get(&target).cloned();if old.as_ref().is_some_and(|r|!r.active.fit.is_subset(&active_ids)||!r.active.held.is_subset(&active_ids)){continue;}
    let groups=cohorts(&active,&target);let stamp=fingerprint(&(&groups.iter().map(|g|(&g.groups,&g.pins,&g.roots,g.members.iter().map(|e|&e.id).collect::<Vec<_>>())).collect::<Vec<_>>(),work,memory));let name=fingerprint(&target);if attempted.get(&name)==Some(&json!(stamp)){continue;}
    let (before,old_model)=(work,old.as_ref().map(|r|&r.active));if let Some((m,receipt))=candidate(&active,&target,old_model,&mut work,memory/5,c)?{retained.insert(target,RetainedGraphModel{active:m,predecessor:old.map(|r|r.active)});selections.push(receipt);attempted.insert(name,json!(stamp));}
    else if work>0&&before>0{attempted.insert(name,json!(stamp));}else{deferred+=1;}
 }
 work=work.saturating_add(reserved_application);
 let mut transfers=vec![];let mut proposals=vec![];let mut transfer_bytes=0u64;
 if !retained.is_empty(){for p in profiles.values(){stop(c)?;if work==0{deferred+=1;break;}
    if !contexts.contains_key(&p.id){if let Some(g)=context(scene,p,&index,index_complete,&mut work,memory/15,c)?{let cost=crate::cognition::engineering::resident_bytes(&json!(g))?.saturating_mul(2);if context_bytes.saturating_add(cost)>memory/4{deferred+=1;continue;}context_bytes+=cost;contexts.insert(p.id.clone(),g);}}
    let Some(g)=contexts.get(&p.id)else{continue;};for r in retained.values(){stop(c)?;if work==0{deferred+=1;break;}let m=&r.active;if !m.fit.is_subset(&active_ids)||!m.held.is_subset(&active_ids){continue;}let basis=active.iter().filter(|e|m.fit.contains(&e.id)||m.held.contains(&e.id)).collect::<Vec<_>>();if basis.iter().any(|e|!current_independent(g,e)){continue;}
        let(sign,pos,neg)=graph_result(g,m.positive.as_ref(),m.negative.as_ref(),&mut work,c)?;
        let (pattern,binding,negative)=match(sign,&pos,&neg){(Sign::Positive,Match::Witness(b),_)=>(&m.positive,b,false),(Sign::Negative,_,Match::Witness(b))=>(&m.negative,b,true),_=>continue};
        let Some(pattern)=pattern.as_ref()else{continue;};let Some(proof_rows)=witness(g,pattern,binding)else{continue;};
        let attributed_contrary=examples.iter().any(|e|e.target==m.target&&e.visual.pin==g.pin&&e.visual.roles==vec![p.id.clone()]&&e.negative!=negative)||scene.occurrences.get(&p.id).is_some_and(|o|o.source_attributes.iter().filter_map(|a|a.get("actualSourceAttributedNativePropertyContext")).any(|r|r["actualCurrentSourcePropertyRoleOccurrenceId"]==p.id&&r["actualSourceStatementConditionalOrModal"]==false&&(r["actualSourceAttributedNativePredicate"]==m.target.predicate||m.target.predicate=="instance_of"&&r["actualSourceAttributedNativePredicate"]=="type")&&r["actualSourceAttributedNativePropertyArity"].as_u64()==Some(m.target.arity)&&(m.target.arity==1||r["actualSourceAttributedNativeClassOrRoleLiteral"]==m.target.literal)&&r["actualSourceAttributedNativeNegativePolarity"].as_bool().is_some_and(|x|x!=negative)));
        let f=region_features(scene,p,&BTreeMap::new());let measured=measured_order_polarity(scene,&m.target,&f);let color=measured_color_alternative(scene,&m.target,&f);
        let measured_contrary=measured.as_ref().is_some_and(|(x,_)|*x!=negative)||!negative&&color.is_some()&&matches!(token(&m.target.predicate.replace('_'," ")).join(" ").as_str(),"dominant color"|"dominant colour"|"primary color"|"primary colour"|"main color"|"main colour");
        let source_refs=proof(basis.iter().flat_map(|e|e.refs.iter().cloned()).chain(g.refs.iter().cloned()).collect());let owner_sources=basis.iter().flat_map(|e|e.owner_sources.iter().cloned()).collect::<BTreeSet<_>>();
        let bound=binding.iter().map(|i|g.roles[*i].clone()).collect::<Vec<_>>();let match_digest=fingerprint(&json!([m.id,pattern,bound,proof_rows,g.scope,g.pin]));
        let receipt=json!({"actualNativeOriginalRootedRelationalConceptModelId":m.id,"actualCurrentSourceOccurrenceId":p.id,"actualCurrentSourceRoleScope":g.scope,"actualCurrentOriginalSourceRasterOrArtifactPin":g.pin,"actualCurrentOriginalSourceGroup":g.group,
            "actualOriginalSourceRelationalConceptTarget":m.target,"conditionalSourceRelationalConceptNegative":negative,"actualOriginalLearnedRootedSourceGraphPattern":pattern,"actualCurrentRootedSourceGraphVariableBindings":bound,
            "actualCurrentRootedSourceGraphOriginalRelationWitnesses":proof_rows,"actualExactRootedSourceGraphMatchDigest":match_digest,"actualIndependentOriginalGraphFitClaimIds":m.fit,"actualIndependentOriginalGraphHeldClaimIds":m.held,
            "actualOriginalSourceRelationalGraphHeldQuality":m.quality,"actualHeldPositiveContrastRejections":m.held_positive_contrast_rejections,"actualHeldNegativeContrastRejections":m.held_negative_contrast_rejections,"actualIndependentOriginalGraphFitHeldAndCurrentSourceDisjoint":true,"actualSourceExplicitCurrentOpposingOriginalAttribution":attributed_contrary,"actualIndependentMeasuredOriginalSourceOpposesStructuralConcept":measured_contrary,"actualIndependentOriginalMeasuredPropertyAlternative":measured,"actualIndependentOriginalMeasuredColorAlternative":color,
            "actualOriginalSourceFactReferences":source_refs,"actualOriginalOwnerUtteranceSourceDependencies":owner_sources,"actualCurrentExactSourceVariableGraphMatchNotPhysicalObjectClassOrCause":true,"actualMissingGraphPatternNeverNegativeByItself":true});
        let cost=crate::cognition::engineering::resident_bytes(&receipt)?.saturating_mul(2);if transfer_bytes.saturating_add(cost)>memory/6{deferred+=1;continue;}transfer_bytes+=cost;transfers.push(receipt.clone());proposals.push((p.id.clone(),receipt));
    }}}
 let models=retained.into_values().collect::<Vec<_>>();let state=json!({"schema":VERSION,"actualOriginalRelationalConceptGraphExperience":rows,"actualRetainedRootedRelationalConceptModels":models,"actualComparedRootedRelationalSourceCohorts":attempted,"actualIndependentRootedSourceGraphConceptSelections":selections,"actualCurrentConditionalRootedSourceConceptTransfers":transfers,"actualOriginalStructuralGraphAcquisitionCompleteWithinGrant":index_complete,"actualResourceDeferredRootedSourceGraphConceptWork":deferred,"actualMissingOriginalLabelOrPatternNeverNegativeEvidence":true,"physicalWorldClassOrIdentityEstablished":false});
 if crate::cognition::engineering::resident_bytes(&state)?.saturating_mul(2)>memory{return Ok(json!({"schema":VERSION,"state":"resource-deferred-preserve-retained-relational-models"}));}
 for(id,receipt)in proposals{if let Some(o)=scene.occurrences.get_mut(&id){o.source_attributes.push(json!({"actualConditionalNativeSourceRelationalConceptEvidence":receipt}));}}
 Ok(state)
}
pub(super) fn retained_roots(v:&Value)->BTreeSet<String>{v["actualOriginalRelationalConceptGraphExperience"].as_array().into_iter().flatten().filter_map(|x|serde_json::from_value::<GraphClaim>(x.clone()).ok()).filter(|e|e.id==claim_id(e)).flat_map(|e|e.roots).collect()}
pub(super) fn surviving(v:&Value,removed:&BTreeSet<String>)->Value{
 if !v.is_object(){return Value::Null;}
 let rows=v["actualOriginalRelationalConceptGraphExperience"].as_array().into_iter().flatten().filter_map(|x|serde_json::from_value::<GraphClaim>(x.clone()).ok()).filter(|e|e.id==claim_id(e)&&e.roots.is_disjoint(removed)).collect::<Vec<_>>();
 let mut models=vec![];for v in v["actualRetainedRootedRelationalConceptModels"].as_array().into_iter().flatten(){let Ok(mut r)=serde_json::from_value::<RetainedGraphModel>(v.clone())else{continue;};let survives=|m:&GraphModel|m.excluded_roots.is_disjoint(removed)&&model_valid(m,&rows);if !survives(&r.active){let Some(m)=r.predecessor.take().filter(survives)else{continue;};r.active=m;}if r.predecessor.as_ref().is_some_and(|p|!survives(p)){r.predecessor=None;}models.push(r);}
 json!({"schema":VERSION,"actualOriginalRelationalConceptGraphExperience":rows,"actualRetainedRootedRelationalConceptModels":models,"actualComparedRootedRelationalSourceCohorts":{}})
}
