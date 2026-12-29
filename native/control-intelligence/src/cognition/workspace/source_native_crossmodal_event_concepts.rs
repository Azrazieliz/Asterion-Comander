//! Native event concepts from independently admitted source semantics and
//! actual projected source episodes. An attributed event may illuminate
//! a measured transition only when its original participants correspond in
//! the same retained source interpretation and the source explicitly links
//! the episode context. Repeated independent schemas are symbolic retained
//! competence, not a model score or an asserted physical cause.
use super::*;
#[path="source_native_functional_event_topology.rs"] mod functional_topology;
const KEY:&str="nativeCrossModalEventConceptExperience";
const VERSION:&str="asterion.control.native-cross-modal-event-concept-experience/1";
type Premise=(Atom,Vec<SourceRef>,Value);
pub(super) struct Grounding{pub premises:BTreeMap<(String,Scope),Vec<Premise>>,pub receipt:Value}

struct Live<'a>{facts:Facts<'a>,docs:BTreeMap<(&'a str,&'a str,String),&'a str>}
impl<'a> Live<'a>{
    fn new(s:&'a Interaction)->Self{
        let docs=s.evidence.explanatory_document_refs().unwrap_or_default().into_iter().map(|(r,p,d,t)|((r,p,d),t)).collect();
        Self{facts:Facts::new(s),docs}
    }
    fn valid(&self,r:&SourceRef)->bool{match r{
        SourceRef::OriginalFact{source_root,source_fact_id,..}=>self.facts.refs([source_fact_id.clone()],&BTreeSet::from([source_root.clone()])).contains(r),
        SourceRef::SelectedArtifactSpan{source_root,source_artifact_sha256,source_byte_span_digest,source_byte_span,source_selected_scope_digest}=>{
            let Some(t)=self.docs.get(&(source_root.as_str(),source_artifact_sha256.as_str(),source_selected_scope_digest.clone()))else{return false;};
            let(Ok(a),Ok(b))=(usize::try_from(source_byte_span[0]),usize::try_from(source_byte_span[1]))else{return false;};
            t.get(a..b).is_some_and(|x|asterion_store::persistence::hash(x.as_bytes())==*source_byte_span_digest)
        }
    }}
    fn all(&self,refs:&[SourceRef])->bool{!refs.is_empty()&&refs.iter().all(|r|self.valid(r))}
}
fn canonical(mut refs:Vec<SourceRef>)->Vec<SourceRef>{refs.sort();refs.dedup();refs}
fn decode_refs(v:&Value)->Vec<SourceRef>{serde_json::from_value(v.clone()).unwrap_or_default()}
#[derive(Clone)]
struct Projected{
    id:String,episode:String,predicate:String,scope:Scope,
    roles:BTreeMap<String,String>,refs:Vec<SourceRef>,context:Vec<(String,String)>,pins:BTreeSet<String>,
}
fn source_pin(o:&Occurrence)->Option<String>{match &o.scope{Scope::Raster{pin,..}|Scope::Artifact{pin,..}=>Some(pin.clone()),_=>None}}
fn projected_frames(scene:&Scene,live:&Live,c:&AtomicBool)->Result<Vec<Projected>,String>{
    let mut result=vec![];
    let parts=scene.relations.values().filter(|r|r.relation==RelationKind::SourcePart).map(|r|((r.from.as_str(),r.to.as_str()),r)).collect::<BTreeMap<_,_>>();
    let mut ordered_links=BTreeMap::<&str,Vec<&Relation>>::new();
    for r in scene.relations.values().filter(|r|r.source_relation=="conditional original source antecedent observation precedes independently held projected response observation"&&r.status==Status::Conditional){ordered_links.entry(&r.from).or_default().push(r);ordered_links.entry(&r.to).or_default().push(r);}
    for o in scene.occurrences.values(){
        stop(c)?;
        for f in o.source_attributes.iter().filter_map(|x|x.get("actualNativeSourceProjectedEventFrame")){
            if f["schema"]!="asterion.control.native-original-source-projected-event-frame/1"||f["actualNativeSourceProjectedEventOccurrenceId"]!=o.id||
                f["conditionalProjectedRelationNotPhysicalActionOrCausalFact"]!=true||f["actualOriginalSourceClockScope"]!=json!(o.scope){continue;}
            let(Some(pred),Some(parent),Some(interval))=(f["actualOriginalSourceProjectedEventPredicate"].as_str(),f["actualOriginalSourceProjectedEventSupport"]["actualOriginalSourceEpisodeOccurrenceId"].as_str(),o.source_interval.as_ref())else{continue;};
            if interval.start>=interval.end||f["actualOriginalSourceEventOrdinalInterval"]!=json!([interval.start,interval.end]){continue;}
            let mut roles=BTreeMap::new();let mut refs=o.source_facts.clone();let mut pins=BTreeSet::new();let mut valid=true;
            for r in f["actualOriginalSourceProjectedEventRoleBindings"].as_array().into_iter().flatten(){
                let(Some(role),Some(id),Some(relation))=(r["actualOriginalNativeSourceEventRole"].as_str(),r["actualOriginalSourceOccurrenceId"].as_str(),r["actualOriginalSourceEventParticipationRelationId"].as_str())else{valid=false;break;};
                let(Some(rel),Some(target))=(scene.relations.get(relation),scene.occurrences.get(id))else{valid=false;break;};
                if rel.from!=o.id||rel.to!=id||rel.relation!=RelationKind::EventParticipation||rel.status!=Status::Conditional||!live.all(&rel.source_facts)||roles.insert(role.into(),id.into()).is_some(){valid=false;break;}
                refs.extend(rel.source_facts.clone());refs.extend(target.source_facts.clone());if let Some(pin)=source_pin(target){pins.insert(pin);}
            }
            if !valid||roles.is_empty()||!live.all(&refs){continue;}
            let Some(episode)=scene.occurrences.get(parent)else{continue;};
            let part=parts.get(&(episode.id.as_str(),o.id.as_str())).filter(|r|live.all(&r.source_facts));
            let Some(part)=part else{continue;};refs.extend(part.source_facts.clone());
            result.push(Projected{id:o.id.clone(),episode:parent.into(),predicate:pred.into(),scope:o.scope.clone(),roles,refs:canonical(refs),context:vec![],pins});
        }
    }
    let index=result.iter().map(|p|(p.id.clone(),(p.episode.clone(),p.predicate.clone(),p.scope.clone()))).collect::<BTreeMap<_,_>>();
    for p in &mut result{
        stop(c)?;
        for r in ordered_links.get(p.id.as_str()).into_iter().flatten(){
            let other=if r.from==p.id{Some((r.to.as_str(),"observed-following-projection"))}else if r.to==p.id{Some((r.from.as_str(),"observed-preceding-projection"))}else{None};
            let Some((id,direction))=other else{continue;};let Some((ep,predicate,scope))=index.get(id)else{continue;};
            if ep!=&p.episode||scope!=&p.scope||!live.all(&r.source_facts){continue;}
            p.context.push((direction.into(),predicate.clone()));p.refs.extend(r.source_facts.clone());
            if let Some(o)=scene.occurrences.get(id){if let Some(pin)=source_pin(o){p.pins.insert(pin);}}
        }
        p.context.sort();p.context.dedup();p.refs=canonical(std::mem::take(&mut p.refs));
    }
    Ok(result)
}
fn selected_references(world:&Value)->BTreeSet<String>{
    world["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten()
        .filter(|r|r["conditionalSharedSourceRecurrenceSelected"]==true)
        .filter_map(|r|r["actualSourceRelationId"].as_str().map(str::to_owned)).collect()
}
fn selected_role_index<'a>(scene:&'a Scene,selected:&BTreeSet<String>,live:&Live,work:&mut u64)->Option<BTreeMap<String,Vec<&'a Relation>>>{let mut index=BTreeMap::<String,Vec<&Relation>>::new();for id in selected{if *work==0{return None;}*work-=1;let Some(r)=scene.relations.get(id)else{continue;};if r.relation!=RelationKind::RoleRecurrence||!live.all(&r.source_facts){continue;}index.entry(r.from.clone()).or_default().push(r);index.entry(r.to.clone()).or_default().push(r);}Some(index)}
fn role_reference(scene:&Scene,a:&str,b:&str,index:&BTreeMap<String,Vec<&Relation>>,live:&Live,work:&mut u64)->Option<Vec<SourceRef>>{
    if a==b{return scene.occurrences.get(a).filter(|o|live.all(&o.source_facts)).map(|o|o.source_facts.clone());}
    // An event may refer to a participant through several independently
    // selected original depictions. Search the actual selected recurrence
    // graph, preserving the original endpoints and every link. A role
    // reference is not transitive physical identity.
    if let Some(r)=index.get(a).into_iter().flatten().find(|r|r.from==b||r.to==b){return Some(canonical(r.source_facts.clone()));}
    let mut queue=std::collections::VecDeque::from([a.to_owned()]);let mut parents=BTreeMap::<String,(String,&Relation)>::new();let mut visited=BTreeSet::from([a.to_owned()]);
    while let Some(at)=queue.pop_front(){for r in index.get(&at).into_iter().flatten(){if *work==0{return None;}*work-=1;let next=if r.from==at{&r.to}else{&r.from};if visited.insert(next.clone()){parents.insert(next.clone(),(at.clone(),*r));queue.push_back(next.clone());}}}
    if !visited.contains(b){return None;}let target=scene.occurrences.get(b)?;let mut refs=target.source_facts.clone();refs.extend(scene.occurrences.get(a)?.source_facts.clone());
    // Distinct competing same-depiction occurrences cannot silently
    // collapse through a chain. Accept exact same observer aliases only.
    for id in visited.iter().filter(|id|id.as_str()!=b){let Some(other)=scene.occurrences.get(id)else{return None;};if other.scope!=target.scope{continue;}let relations=index.get(id).into_iter().flatten().copied().filter(|r|r.from==b||r.to==b).collect::<Vec<_>>();let Some((rr,_))=source_native_projection_individuation::exact_observer_alias(other,target,&relations)else{return None;};refs.extend(rr);}
    let mut at=b.to_owned();while at!=a{let (previous,r)=parents.get(&at)?;refs.extend(r.source_facts.clone());at=previous.clone();}Some(canonical(refs))
}
fn explicit_context(scene:&Scene,p:&Projected,attributed_roots:&BTreeSet<String>,live:&Live)->Option<Vec<SourceRef>>{
    let ep=scene.occurrences.get(&p.episode)?;
    for attr in &ep.source_attributes{
        let ctx=&attr["actualOriginalSourceCrossModalEpisodeAssociations"];
        let mut presentation=BTreeMap::<&str,Vec<SourceRef>>::new();
        for row in ctx["actualOriginalEpisodePresentationAssociations"].as_array().into_iter().flatten(){
            let(Some(id),Some(link))=(row["actualIndependentSourcePresentationIntervalOccurrenceId"].as_str(),row["actualOriginalClockCorrespondenceRelationId"].as_str())else{continue;};
            let Some(r)=scene.relations.get(link)else{continue;};
            if r.from==p.episode&&r.to==id&&live.all(&r.source_facts){presentation.insert(id,r.source_facts.clone());}
        }
        for row in ctx["actualOriginalEpisodeAttributedDocumentAssociations"].as_array().into_iter().flatten(){
            let(Some(root),Some(id),Some(link))=(row["actualOriginalDocumentSourceRoot"].as_str(),row["actualOriginalSourcePresentationOccurrenceId"].as_str(),row["actualOriginalAttributedDocumentSourceReferenceRelationId"].as_str())else{continue;};
            if !attributed_roots.contains(root){continue;}
            let(Some(base),Some(r))=(presentation.get(id),scene.relations.get(link))else{continue;};
            let other=if r.from==id{r.to.as_str()}else if r.to==id{r.from.as_str()}else{continue;};
            if scene.occurrences.get(other).is_none_or(|o|o.source_root!=root)||!live.all(&r.source_facts){continue;}
            let mut refs=base.clone();refs.extend(r.source_facts.clone());return Some(canonical(refs));
        }
        for row in ctx["actualOriginalEpisodeAcousticClockAssociations"].as_array().into_iter().flatten(){
            if row["actualBoundedSourceClockOverlapEstablished"]!=true{continue;}
            let(Some(visual),Some(audio),Some(link))=(row["actualOriginalVisualPresentationIntervalOccurrenceId"].as_str(),row["actualOriginalAcousticIntervalOccurrenceId"].as_str(),row["actualConditionalSourceClockAssociationRelationId"].as_str())else{continue;};
            if !scene.occurrences.get(audio).is_some_and(|o|attributed_roots.contains(&o.source_root)){continue;}
            let(Some(base),Some(r))=(presentation.get(visual),scene.relations.get(link))else{continue;};
            if r.from!=visual||r.to!=audio||!live.all(&r.source_facts){continue;}
            let mut refs=base.clone();refs.extend(r.source_facts.clone());return Some(canonical(refs));
        }
    }
    None
}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Example{identity:String,signature:String,projected_predicate:String,native_predicate:String,negative:bool,
    role_map:BTreeMap<String,String>,context:Vec<(String,String)>,#[serde(default,skip_serializing_if="BTreeSet::is_empty")]projected_slots:BTreeSet<String>,episode:String,clock_scope:Scope,
    roots:BTreeSet<String>,pins:BTreeSet<String>,refs:Vec<SourceRef>,
    // Older examples enforced distinct participant targets. Preserve
    // their identity; new learning records actual role co-reference
    // classes so new projections cannot merge/split those participants.
    #[serde(default,skip_serializing_if="Vec::is_empty")]role_identity_classes:Vec<Vec<String>>,#[serde(default,skip_serializing_if="Option::is_none")]topology:Option<functional_topology::Topology>}
fn signature(p:&Projected)->String{fingerprint(&(&p.predicate,p.roles.keys().collect::<Vec<_>>(),&p.context))}
fn example_id(e:&Example)->String{if let Some(t)=&e.topology{fingerprint(&(&e.signature,&e.projected_predicate,&e.native_predicate,&e.negative,&e.role_map,&e.context,&e.projected_slots,&e.episode,&e.clock_scope,&e.roots,&e.pins,&e.refs,&e.role_identity_classes,t))}else if !e.role_identity_classes.is_empty(){fingerprint(&(&e.signature,&e.projected_predicate,&e.native_predicate,e.negative,&e.role_map,&e.context,&e.projected_slots,&e.episode,&e.clock_scope,&e.roots,&e.pins,&e.refs,&e.role_identity_classes))}else if e.projected_slots.is_empty(){fingerprint(&(&e.signature,&e.projected_predicate,&e.native_predicate,e.negative,&e.role_map,&e.context,&e.episode,&e.clock_scope,&e.roots,&e.pins,&e.refs))}else{fingerprint(&(&e.signature,&e.projected_predicate,&e.native_predicate,e.negative,&e.role_map,&e.context,&e.projected_slots,&e.episode,&e.clock_scope,&e.roots,&e.pins,&e.refs))}}
fn independent(a:&Example,b:&Example)->bool{a.episode!=b.episode&&a.clock_scope!=b.clock_scope&&a.roots.is_disjoint(&b.roots)&&a.pins.is_disjoint(&b.pins)}
fn role_classes(e:&Example)->Vec<Vec<String>>{
    if e.role_identity_classes.is_empty(){e.role_map.keys().map(|r|vec![r.clone()]).collect()}else{e.role_identity_classes.clone()}
}
fn valid_roles(e:&Example)->bool{
 let classes=role_classes(e);let mut all=BTreeSet::new();
 !classes.is_empty()&&classes.iter().all(|c|!c.is_empty()&&c.iter().all(|r|e.role_map.contains_key(r)&&all.insert(r.clone())))&&all.len()==e.role_map.len()
}
fn identity_compatible(p:&Projected,e:&Example)->bool{
    let mut groups=BTreeSet::new();for class in role_classes(e){
        let Some(slot)=class.first().and_then(|r|e.role_map.get(r)).and_then(|r|p.roles.get(r))else{return false;};
        if !groups.insert(slot)||class.iter().any(|r|e.role_map.get(r).and_then(|r|p.roles.get(r))!=Some(slot)){return false;}
    }true
}
fn valid_example(e:&Example,live:&Live)->bool{e.identity==example_id(e)&&valid_roles(e)&&!e.roots.is_empty()&&!e.pins.is_empty()&&live.all(&e.refs)&&e.topology.as_ref().is_none_or(|t|functional_topology::valid_topology(t,e,live))}
fn retained(s:&Interaction,live:&Live)->Vec<Example>{
    let state=&s.discourse[KEY];if state["schema"]!=VERSION||state["digest"]!=fingerprint(&state["examples"]){return vec![];}
    state["examples"].as_array().into_iter().flatten().filter_map(|r|serde_json::from_value::<Example>(r.clone()).ok()).filter(|e|valid_example(e,live)).collect()
}
fn atom(p:&str,args:Vec<Value>,negative:bool)->Atom{Atom{predicate:p.into(),arguments:args,negative}}
fn offer(out:&mut Grounding,world:&str,scope:&Scope,a:Atom,refs:Vec<SourceRef>,witness:Value){
    if a.validate(true).is_err()||refs.is_empty(){return;}
    let entry=out.premises.entry((world.into(),scope.clone())).or_default();
    if !entry.iter().any(|(x,r,_)|x==&a&&r==&refs){entry.push((a,refs,witness));}
}
#[derive(Clone)]
struct Mapping{source_event:String,projected:String,refs:Vec<SourceRef>,roles:Vec<(String,String)>,native_predicate:String,negative:bool,witness:Value,example:Option<Example>}
#[derive(Clone)]
struct Candidate{target:String,slots:Vec<String>,refs:Vec<SourceRef>}
#[derive(Clone)]
struct IdentityGroup{source:String,roles:BTreeSet<String>,candidates:Vec<Candidate>}
enum MappingAttempt{Resolved(Mapping),Unresolved(Value)}
/// Complete source-wide participant correspondence. A direct lexical/role
/// comparison by itself may admit two targets; the jointly injective mapping
/// across distinct original participants can still be uniquely established.
/// Two actual assignments disprove uniqueness, not prove their exhaustive
/// inventory. One assignment is qualified only after the remaining search
/// finishes within the current real work grant.
fn joint_assignments(groups:&[IdentityGroup],work:&mut u64,c:&AtomicBool)->Result<(Vec<Vec<usize>>,bool),String>{
    if groups.is_empty()||groups.iter().any(|g|g.candidates.is_empty()){return Ok((vec![],true));}
    let mut order=(0..groups.len()).collect::<Vec<_>>();order.sort_by_key(|&i|(groups[i].candidates.len(),i));
    let mut next=vec![0usize;groups.len()];let mut chosen=vec![None;groups.len()];
    let mut used=BTreeSet::new();let mut found=Vec::new();let mut at=0usize;
    loop{
        stop(c)?;
        if at==order.len(){
            let mut answer=vec![0;groups.len()];for (i,&g) in order.iter().enumerate(){answer[g]=chosen[i].ok_or("E_INTEGRITY: native event binding cursor")?;}found.push(answer);
            if found.len()>1{return Ok((found,false));}
            at-=1;let i=chosen[at].take().ok_or("E_INTEGRITY: native event binding backtrack")?;used.remove(&groups[order[at]].candidates[i].target);continue;
        }
        let g=&groups[order[at]];
        if next[at]>=g.candidates.len(){
            next[at]=0;if at==0{return Ok((found,true));}
            at-=1;let i=chosen[at].take().ok_or("E_INTEGRITY: native event binding backtrack")?;used.remove(&groups[order[at]].candidates[i].target);continue;
        }
        if *work==0{return Ok((found,false));}*work-=1;
        let i=next[at];next[at]+=1;
        if !used.insert(g.candidates[i].target.clone()){continue;}
        chosen[at]=Some(i);at+=1;
    }
}
fn assignment_receipt(groups:&[IdentityGroup],indices:&[usize])->Vec<Value>{
    groups.iter().zip(indices).map(|(g,&i)|{let r=&g.candidates[i];json!({"actualOriginalAttributedParticipantOccurrence":g.source,"actualOriginalAttributedNativeEventRoles":g.roles,"actualCurrentProjectedParticipantOccurrence":r.target,"actualCompatibleOriginalProjectedRoleSlots":r.slots,"actualSelectedSourceRoleReferenceFacts":r.refs})}).collect()
}
fn domains_receipt(groups:&[IdentityGroup])->Vec<Value>{
    groups.iter().map(|g|json!({"actualOriginalAttributedParticipantOccurrence":g.source,"actualOriginalAttributedNativeEventRoles":g.roles,
        "actualOriginalProjectedParticipantAlternatives":g.candidates.iter().map(|r|json!({"actualOriginalProjectedParticipantOccurrence":r.target,"actualCompatibleOriginalProjectedRoleSlots":r.slots,"actualSourceRoleReferenceFacts":r.refs})).collect::<Vec<_>>()})).collect()
}
fn map_event(scene:&Scene,p:&Projected,f:&Value,selected:&BTreeMap<String,Vec<&Relation>>,live:&Live,work:&mut u64,c:&AtomicBool)->Result<Option<MappingAttempt>,String>{
    if f["conditionalOriginalSourceEventFrameAnchorQualified"]!=true||
        f["actualOriginalSourceEventFrameNotObservedPhysicalActionOrCausalFact"]!=true{return Ok(None);}
    let mut additional_unresolved=f["actualUnresolvedAdditionalArgumentCount"].as_u64().unwrap_or(1)>0;
    let Some(source_event)=f["actualConditionalSourceSemanticEventId"].as_str()else{return Ok(None);};
    let Some(predicate)=f["actualOriginalAttributedEventPredicate"].as_str()else{return Ok(None);};
    let negative=f["actualOriginalAttributedEventPolarity"]==true;
    let mut refs=decode_refs(&f["actualOriginalSourceFactReferences"]);
    if !live.all(&refs){return Ok(None);}
    let attributed_roots=roots(&refs).into_iter().collect::<BTreeSet<_>>();
    let Some(linked)=explicit_context(scene,p,&attributed_roots,live)else{return Ok(None);};
    refs.extend(linked.clone());refs.extend(p.refs.clone());
    let Some(args)=f["actualOriginalNativeEventArguments"].as_array()else{return Ok(None);};
    // Roles referring to the *same already source-bound occurrence* share
    // its original participant identity. Different source ids remain
    // different variables, regardless of repeated role labels/geometry.
    let mut source_roles=BTreeMap::<String,BTreeSet<String>>::new();
    for arg in args{
        if arg["conditionalBindingQualified"]!=true||arg["actualOriginalArgumentPolarity"]==true{additional_unresolved=true;continue;}
        let(Some(role),Some(source))=(arg["actualNativeSourceEventArgumentRole"].as_str(),arg["actualConditionalBoundSourceOccurrence"].as_str())else{return Ok(None);};
        source_roles.entry(source.into()).or_default().insert(role.into());
    }
    if source_roles.is_empty(){return Ok(None);}
    let mut targets=BTreeMap::<String,Vec<String>>::new();
    for (role,target) in &p.roles{targets.entry(target.clone()).or_default().push(role.clone());}
    let mut groups=Vec::new();let mut construction_complete=true;
    for (source,roles) in source_roles{
        stop(c)?;
        let mut candidates=Vec::new();
        for (target,slots) in &targets{
            if *work==0{construction_complete=false;break;}*work-=1;
            if let Some(rr)=role_reference(scene,&source,target,selected,live,work){candidates.push(Candidate{target:target.clone(),slots:slots.clone(),refs:rr});}
            if *work==0{construction_complete=false;break;}
        }
        if candidates.is_empty()&&construction_complete{return Ok(None);}
        groups.push(IdentityGroup{source,roles,candidates});
    }
    let (assignments,complete)=if construction_complete{joint_assignments(&groups,work,c)?}else{(vec![],false)};
    if complete&&assignments.is_empty(){return Ok(None);}
    if !complete||assignments.len()!=1||additional_unresolved{
        return Ok(Some(MappingAttempt::Unresolved(json!({"actualOriginalAttributedEventFrame":f,"actualOriginalProjectedEventOccurrenceId":p.id,"actualOriginalProjectedEpisodeId":p.episode,
            "actualOriginalJointParticipantSourceRoleDomains":domains_receipt(&groups),"actualCompetingCompleteOriginalParticipantAssignments":assignments.iter().map(|a|assignment_receipt(&groups,a)).collect::<Vec<_>>(),
            "actualOriginalParticipantDomainAcquisitionComplete":construction_complete,"actualOriginalJointAssignmentSearchComplete":complete,"actualOriginalIndependentEpisodeContextFacts":linked,"actualConditionalNativeSourceEventMeaning":predicate,
            "actualUnresolvedOrSignedAdditionalNativeArgumentsRemain":additional_unresolved,"actualSourceParticipantBindingUnresolved":true,"sourceStatementNotIndependentProofOfPhysicalActionOrCausalMechanism":true}))));
    }
    let assignment=&assignments[0];let mut role_map=BTreeMap::new();let mut actual_roles=Vec::new();let mut evidence=vec![];let mut classes=Vec::new();let mut reusable=true;let mut seen_roles=BTreeSet::new();let mut used_slots=BTreeSet::new();
    for (g,&i) in groups.iter().zip(assignment){
        let r=&g.candidates[i];refs.extend(r.refs.iter().cloned());
        classes.push(g.roles.iter().cloned().collect::<Vec<_>>());
        for role in &g.roles{
            if !seen_roles.insert(role.clone()){reusable=false;} // set-valued role: direct event remains usable; a single-slot schema cannot encode it.
            if let [slot]=r.slots.as_slice(){if role_map.insert(role.clone(),slot.clone()).is_some(){reusable=false;}}
            else{reusable=false;} // role target known; alternative projected slot names remain unresolved.
            used_slots.extend(r.slots.iter().cloned());actual_roles.push((role.clone(),r.target.clone()));
            evidence.push(json!({"actualOriginalNativeEventRole":role,"actualOriginalAttributedSourceOccurrence":g.source,
                "actualOriginalProjectedEventRole":if r.slots.len()==1{json!(r.slots[0])}else{Value::Null},"actualCompatibleOriginalProjectedEventRoles":r.slots,
                "actualOriginalProjectedRoleOccurrence":r.target,"actualSelectedSourceRoleReferenceFacts":r.refs,
                "actualNativeParticipantCoReferenceRoles":g.roles,"actualProjectedRoleSlotIndividuationComplete":r.slots.len()==1}));
        }
    }
    actual_roles.sort();classes.sort();let refs=canonical(refs);
    let mut pins=p.pins.clone();for g in &groups{if let Some(pin)=scene.occurrences.get(&g.source).and_then(source_pin){pins.insert(pin);}}
    let example=if reusable{
        let mut e=Example{identity:String::new(),signature:signature(p),projected_predicate:p.predicate.clone(),native_predicate:predicate.into(),
            negative,role_map,context:p.context.clone(),projected_slots:p.roles.keys().cloned().collect(),episode:p.episode.clone(),clock_scope:p.scope.clone(),
            roots:roots(&refs).into_iter().collect(),pins,refs:refs.clone(),role_identity_classes:classes.clone(),topology:None};
        e.identity=example_id(&e);Some(e)
    }else{None};
    let witness=json!({"actualOriginalAttributedEventFrame":f,"actualOriginalProjectedEventOccurrenceId":p.id,
        "actualOriginalProjectedEpisodeId":p.episode,"actualOriginalSourceRoleCorrespondenceEvidence":evidence,
        "actualOriginalJointParticipantSourceRoleDomains":domains_receipt(&groups),"actualSelectedJointOriginalParticipantAssignment":assignment_receipt(&groups,assignment),
        "actualOriginalJointAssignmentSearchComplete":true,"actualOriginalDistinctParticipantVariablesPreserved":true,
        "actualOriginalNativeRoleCoReferenceClasses":classes,"actualOriginalIndependentEpisodeContextFacts":linked,"actualConditionalNativeSourceEventMeaning":predicate,
        "actualOriginalAdditionalProjectedRoleSlotsNotAttributedToSourceEvent":p.roles.keys().filter(|r|!used_slots.contains(*r)).collect::<Vec<_>>(),
        "actualReusableSingleSlotRoleSchemaQualified":example.is_some(),"sourceStatementNotIndependentProofOfPhysicalActionOrCausalMechanism":true});
    Ok(Some(MappingAttempt::Resolved(Mapping{source_event:source_event.into(),projected:p.id.clone(),refs,roles:actual_roles,native_predicate:predicate.into(),negative,witness,example})))
}
/// Discover a transferable event substructure from independently retained
/// examples. A richer current event may have additional observed slots
/// or temporal neighbors without invalidating the known semantic relation.
/// All prior matching counterexamples must be considered for that exact
/// candidate pattern; a missing current context stays unresolved.
fn generalizations<'a>(p:&Projected,prior:&'a[Example],work:&mut u64,c:&AtomicBool)->Result<Option<Vec<(String,bool,BTreeMap<String,String>,Vec<&'a Example>,Value)>>,String>{
 let roots_current=roots(&p.refs).into_iter().collect::<BTreeSet<_>>();let slots=p.roles.keys().cloned().collect::<BTreeSet<_>>();let ctx=p.context.iter().cloned().collect::<BTreeSet<_>>();
 let mut eligible=Vec::new();for e in prior{stop(c)?;if *work==0{return Ok(None);}*work-=1;if e.projected_predicate==p.predicate&&e.episode!=p.episode&&e.clock_scope!=p.scope&&e.roots.is_disjoint(&roots_current)&&e.pins.is_disjoint(&p.pins)&&e.role_map.values().all(|r|slots.contains(r))&&identity_compatible(p,e){eligible.push(e);}}
 let mut out=Vec::new();let mut seen=BTreeSet::new();for i in 0..eligible.len(){for j in i+1..eligible.len(){stop(c)?;if *work==0{return Ok(None);}*work-=1;let(a,b)=(eligible[i],eligible[j]);if !independent(a,b)||a.native_predicate!=b.native_predicate||a.negative!=b.negative||a.role_map!=b.role_map||role_classes(a)!=role_classes(b){continue;}
  let x=a.context.iter().cloned().collect::<BTreeSet<_>>();let y=b.context.iter().cloned().collect::<BTreeSet<_>>();let common=x.intersection(&y).cloned().collect::<BTreeSet<_>>();if !common.is_subset(&ctx){continue;}
  let sa=if a.projected_slots.is_empty(){a.role_map.values().cloned().collect()}else{a.projected_slots.clone()};let sb=if b.projected_slots.is_empty(){b.role_map.values().cloned().collect()}else{b.projected_slots.clone()};let required=sa.intersection(&sb).cloned().collect::<BTreeSet<_>>();if !required.is_subset(&slots){continue;}
  let pattern=fingerprint(&(&required,&common,&a.native_predicate,a.negative,&a.role_map,role_classes(a)));if !seen.insert(pattern.clone()){continue;}
  let mut matches=Vec::new();let mut opposed=Vec::new();for e in &eligible{if *work==0{return Ok(None);}*work-=1;let es=if e.projected_slots.is_empty(){e.role_map.values().cloned().collect()}else{e.projected_slots.clone()};let ec=e.context.iter().cloned().collect::<BTreeSet<_>>();if !required.is_subset(&es)||!common.is_subset(&ec){continue;}if e.native_predicate==a.native_predicate&&e.negative==a.negative&&e.role_map==a.role_map&&role_classes(e)==role_classes(a){matches.push(*e);}else{opposed.push(e.identity.clone());}}
  let row=json!({"actualAcquiredOriginalEventSubstructureIdentity":pattern,"actualRequiredProjectedRoleSlots":required,"actualRequiredOriginalTemporalContext":common,"actualRequiredNativeParticipantCoReferenceClasses":role_classes(a),"actualIndependentSourceSupportingEventExamples":matches.iter().map(|e|&e.identity).collect::<Vec<_>>(),"actualOriginalCompetingEventMeaningExamples":opposed,"actualSourceCurrentAdditionalProjectedRoles":slots.difference(&required).collect::<Vec<_>>(),"actualSourceCurrentAdditionalTemporalContext":ctx.difference(&common).collect::<Vec<_>>(),"actualSourcePatternNotPhysicalActionIdentityOrCause":true});
  out.push((a.native_predicate.clone(),a.negative,a.role_map.clone(),matches,row));
 }}Ok(Some(out))
}
fn ordered(p:&Projected,q:&Projected,scene:&Scene,predicate:&str,negative:bool)->Option<bool>{
    if p.scope!=q.scope{return None;}
    let a=scene.occurrences.get(&p.id)?.source_interval.as_ref()?;let b=scene.occurrences.get(&q.id)?.source_interval.as_ref()?;
    let ag=i64::try_from(a.guard).ok()?;let bg=i64::try_from(b.guard).ok()?;
    let before=a.end.saturating_add(ag)<=b.start.saturating_sub(bg);
    let after=b.end.saturating_add(bg)<=a.start.saturating_sub(ag);
    match predicate{
        "event_before"=>if before{Some(!negative)}else if after{Some(negative)}else{None},
        "event_after"=>if after{Some(!negative)}else if before{Some(negative)}else{None},
        "event_causes"|"event_cause"|"event_result"=>if negative{None}else if before{Some(true)}else if after{Some(false)}else{None},
        _=>None,
    }
}
/// Source-specific event concept acquisition and conditional transfer.
pub(super) fn analyze(scene:&Scene,s:&Interaction,joint:&Value,attributed:&Value,composition:&source_native_event_composition::Composition,grant:&Value,c:&AtomicBool)->Result<Grounding,String>{
    let live=Live::new(s);let mut work=grant["work"].as_u64().unwrap_or(10000)/8;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;
    let projected=projected_frames(scene,&live,c)?;
    let mut out=Grounding{premises:BTreeMap::new(),receipt:Value::Null};
    let prior=retained(s,&live);
    if projected.is_empty(){let models=functional_topology::surviving_models(functional_topology::saved(s),&prior);out.receipt=json!({"schema":VERSION,"actualRetainedSourceEventExamples":prior,"actualNativeFunctionalEventTopologyModels":models});return Ok(out);}
    let mut model_work=work/6;work=work.saturating_sub(model_work);
    let topology_models=functional_topology::fit_models(&prior,functional_topology::saved(s),&mut model_work,memory/4,c)?;
    work=work.saturating_add(model_work);
    let frames=attributed["actualOriginalSourceMultiRoleEventFrames"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let mut examples=prior.clone();let mut seen=prior.iter().map(|e|e.identity.clone()).collect::<BTreeSet<_>>();
    let mut mapping_rows=vec![];let mut transfer_rows=vec![];let mut functional_rows=vec![];let mut temporal_rows=vec![];let mut deferred=0usize;
    let index=projected.iter().map(|p|(p.id.as_str(),p)).collect::<BTreeMap<_,_>>();
    let mut worlds=joint["actualCompetingWholeSceneInterpretations"].as_array().cloned().unwrap_or_default();
    if worlds.is_empty(){worlds.push(json!({"conditionalSceneInterpretationId":"measured-source-only","actualConditionalMeaningAssignments":[],"actualConditionalSourceRecurrenceAssignments":[]}));}
    let all_world_ids=worlds.iter().filter_map(|w|w["conditionalSceneInterpretationId"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
    let acquisition_complete=joint["allAlternativeDomainsIndependentlyExcludedAndSolved"]==true&&joint["actualAlternativeInterpretationsDeferredFromPresentation"].as_u64()==Some(0);
    let mut fresh=BTreeMap::<String,(Example,BTreeSet<String>)>::new();
    let mut native_bytes=0u64;let mut world_count=worlds.len()as u64;
    for world in worlds{
        stop(c)?;
        let Some(wid)=world["conditionalSceneInterpretationId"].as_str()else{continue;};
        let selected=selected_references(&world);
        let selected_h=world["actualConditionalMeaningAssignments"].as_array().into_iter().flatten().filter_map(|r|r["conditionalChosenSemanticHypothesisId"].as_str()).collect::<BTreeSet<_>>();
        let mut local=work/world_count.max(1);world_count=world_count.saturating_sub(1);let before=local;let Some(selected)=selected_role_index(scene,&selected,&live,&mut local)else{deferred+=1;work=work.saturating_sub(before.saturating_sub(local));continue;};
        let mut topologies=BTreeMap::<String,functional_topology::Topology>::new();let mut mappings=Vec::<Mapping>::new();let mut unresolved_sources=BTreeSet::new();let mut unresolved_projected=BTreeSet::new();
        for f in frames.iter().filter(|f|f["actualAnchorSemanticHypothesisId"].as_str().is_some_and(|id|selected_h.contains(id))){
            for p in &projected{
                stop(c)?;if local==0{deferred+=1;break;}local-=1;
                match map_event(scene,p,f,&selected,&live,&mut local,c)?{
                    Some(MappingAttempt::Resolved(mapping))=>mappings.push(mapping),
                    Some(MappingAttempt::Unresolved(witness))=>{
                        if let Some(id)=f["actualConditionalSourceSemanticEventId"].as_str(){unresolved_sources.insert(id.to_owned());}
                        unresolved_projected.insert(p.id.clone());
                        let row=json!({"actualSceneInterpretationId":wid,"actualConditionalEventMappingQualified":false,"actualOriginalCrossModalNativeEventMapping":witness});
                        let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);
                        if native_bytes.saturating_add(cost)<=memory{native_bytes+=cost;mapping_rows.push(row);}else{deferred+=1;}
                    },None=>{}
                }
            }
        }
        // A single original attributed event cannot be attached to several
        // competing observed event occurrences by traversal order.
        let mut counts=BTreeMap::<String,BTreeSet<String>>::new();for m in &mappings{counts.entry(m.source_event.clone()).or_default().insert(m.projected.clone());}
        let mut projected_meanings=BTreeMap::<String,BTreeSet<String>>::new();for m in &mappings{projected_meanings.entry(m.projected.clone()).or_default().insert(fingerprint(&(&m.native_predicate,m.negative,&m.roles)));}
        let mut unique=BTreeMap::<String,Mapping>::new();let mut interpreted=BTreeSet::new();
        for mut m in mappings{
            let qualified=counts.get(&m.source_event).is_some_and(|v|v.len()==1)&&projected_meanings.get(&m.projected).is_some_and(|v|v.len()==1)&&local>0&&!unresolved_sources.contains(&m.source_event)&&!unresolved_projected.contains(&m.projected);
            let row=json!({"actualSceneInterpretationId":wid,"actualConditionalEventMappingQualified":qualified,"actualOriginalCrossModalNativeEventMapping":m.witness});
            let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);
            if native_bytes.saturating_add(cost)>memory{deferred+=1;continue;}
            native_bytes+=cost;mapping_rows.push(row);
            if !qualified{continue;}
            let p=index[m.projected.as_str()];
            if m.example.is_some()&&!topologies.contains_key(&p.id){
                let t=functional_topology::acquire(scene,p,&index,&selected,&live,&mut local,c)?;
                topologies.insert(p.id.clone(),t);
            }
            if let(Some(e),Some(t))=(m.example.as_mut(),topologies.get(&p.id).filter(|t|functional_topology::usable(t))){
                e.refs=canonical(e.refs.iter().cloned().chain(functional_topology::topology_refs(t).iter().cloned()).collect());
                e.roots=roots(&e.refs).into_iter().collect();e.pins.extend(functional_topology::topology_pins(t).clone());
                e.topology=Some(t.clone());e.identity=example_id(e);
            }
            let witness=json!({"actualNativeCrossModalOriginalEventMeaningGrounding":m.witness,"actualNativeCrossModalEventConceptExampleId":m.example.as_ref().map(|e|&e.identity),"actualOriginalProjectedEventOccurrenceId":p.id,"conditionalOriginalEventMeaningNotPhysicalEvent":true});
            offer(&mut out,wid,&p.scope,atom("event_relation",vec![json!(p.id),json!(m.native_predicate)],m.negative),m.refs.clone(),witness.clone());
            for(role,target)in &m.roles{offer(&mut out,wid,&p.scope,atom("event_argument",vec![json!(p.id),json!(role),json!(target)],false),m.refs.clone(),witness.clone());}
            interpreted.insert(p.id.clone());
            if let Some(e)=&m.example{fresh.entry(e.identity.clone()).or_insert_with(||(e.clone(),BTreeSet::new())).1.insert(wid.into());}
            unique.insert(m.source_event.clone(),m);
        }
        // Use only *prior* independently acquired original examples, never
        // the current interpretation for both schema creation and transfer.
        for p in projected.iter().filter(|p|!interpreted.contains(&p.id)&&!projected_meanings.contains_key(&p.id)&&!unresolved_projected.contains(&p.id)){
            if local==0{deferred+=1;break;}local-=1;
            let sig=signature(p);let Some(patterns)=generalizations(p,&prior,&mut local,c)?else{deferred+=1;break;};
            // Held-functional inference can transfer a native event concept
            // across a genuinely new observer primitive through its actual
            // time-ordered participant topology.
            let mut functional=vec![];
            if !topology_models.is_empty(){
                if !topologies.contains_key(&p.id){let t=functional_topology::acquire(scene,p,&index,&selected,&live,&mut local,c)?;topologies.insert(p.id.clone(),t);}
                if let Some(t)=topologies.get(&p.id){functional=functional_topology::predictions(p,t,&topology_models,&prior,&mut local,c)?;}
            }
            if !functional.is_empty(){
                let outcomes=functional.iter().map(|(pred,neg,map,_,row)|fingerprint(&(pred,neg,map,&row["actualDistinctOriginalParticipantCoReferenceClasses"]))).collect::<BTreeSet<_>>();
                let legacy_compatible=patterns.iter().all(|(pred,neg,map,_,_)|functional.iter().any(|(q,n,m,_,_)|q==pred&&n==neg&&m==map));
                let qualified=outcomes.len()==1&&legacy_compatible&&local>0;
                let row=json!({"actualSceneInterpretationId":wid,"actualCurrentOriginalProjectedEventOccurrence":p.id,"actualHeldQualifiedFunctionalEventAlternatives":functional.iter().map(|x|&x.4).collect::<Vec<_>>(),"actualFunctionalEventMeaningCompatibleWithExistingSourcePatternAlternatives":legacy_compatible,"conditionalNewIndependentSourceEventMeaningQualified":qualified,"actualOriginalSemanticTransferCrossesUnseenProjectedObserverPrimitive":true,"physicalActionOrCauseEstablished":false});
                let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);
                if native_bytes.saturating_add(cost)>memory{deferred+=1;continue;}
                native_bytes+=cost;functional_rows.push(row.clone());
                if !qualified{continue;}
                let (pred,negative,map,refs,witness)=&functional[0];
                offer(&mut out,wid,&p.scope,atom("event_relation",vec![json!(p.id),json!(pred)],*negative),refs.clone(),witness.clone());
                for(role,slot)in map{if let Some(id)=p.roles.get(slot){offer(&mut out,wid,&p.scope,atom("event_argument",vec![json!(p.id),json!(role),json!(id)],false),refs.clone(),witness.clone());}}
                continue;
            }
            if patterns.is_empty(){continue;}
            let exact=patterns.iter().filter(|(_,_,_,examples,proof)|proof["actualOriginalCompetingEventMeaningExamples"].as_array().is_some_and(Vec::is_empty)&&examples.iter().filter(|e|e.signature==sig).any(|a|examples.iter().filter(|e|e.signature==sig).any(|b|independent(a,b)))).collect::<Vec<_>>();
            let chosen=if exact.is_empty(){patterns.iter().collect::<Vec<_>>()}else{exact};
            let outcomes=chosen.iter().map(|(p,n,m,_,proof)|fingerprint(&(p,n,m,&proof["actualRequiredNativeParticipantCoReferenceClasses"]))).collect::<BTreeSet<_>>();
            let unique_unopposed=outcomes.len()==1&&chosen.iter().all(|(_,_,_,_,proof)|proof["actualOriginalCompetingEventMeaningExamples"].as_array().is_some_and(Vec::is_empty));
            let alternatives=patterns.iter().map(|(pred,neg,_,_,proof)|json!({"actualConditionalNativeEventPredicate":pred,"actualConditionalNativeEventNegativePolarity":neg,"actualIndependentSourceAcquiredEventPattern":proof})).collect::<Vec<_>>();
            let row=json!({"actualSceneInterpretationId":wid,"actualOriginalCurrentProjectedEventOccurrenceId":p.id,"actualOriginalProjectedEventStructuralSignature":sig,"actualCompetingIndependentSourceEventConcepts":alternatives,"conditionalNewIndependentSourceEventMeaningQualified":unique_unopposed,"physicalActionOrCauseEstablished":false});
            let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if native_bytes.saturating_add(cost)>memory{deferred+=1;continue;}native_bytes+=cost;transfer_rows.push(row.clone());if !unique_unopposed{continue;}
            let(pred,negative,map,examples,_)=chosen[0];let mut refs=p.refs.clone();for e in examples{refs.extend(e.refs.clone());}let refs=canonical(refs);
            offer(&mut out,wid,&p.scope,atom("event_relation",vec![json!(p.id),json!(pred)],*negative),refs.clone(),row.clone());
            for(role,p_role)in map{if let Some(id)=p.roles.get(p_role){offer(&mut out,wid,&p.scope,atom("event_argument",vec![json!(p.id),json!(role),json!(id)],false),refs.clone(),row.clone());}}
        }
        // Compose original source-reported inter-event relations with
        // actually mapped projected event frames. Measured order may
        // support or oppose the account; it never proves physical cause.
        for r in composition.by_world.get(wid).into_iter().flatten(){
            stop(c)?;if local==0{deferred+=1;break;}local-=1;
            if r["conditionalInterEventRulePremiseQualified"]!=true{continue;}
            let statement=&r["actualExactOriginalNativeInterEventAtom"];let args=&r["actualConditionalSourceScopedInterEventArguments"];
            let(Some(pred),Some(a),Some(b))=(statement["predicate"].as_str(),args[0].as_str(),args[1].as_str())else{continue;};
            if args.as_array().is_none_or(|v|v.len()!=2){continue;}
            let(Some(a),Some(b))=(unique.get(a),unique.get(b))else{continue;};let(p,q)=(index[a.projected.as_str()],index[b.projected.as_str()]);
            if p.id==q.id||p.scope!=q.scope{continue;}
            let negative=statement["negative"]==true;let order=ordered(p,q,scene,pred,negative);
            let mut refs=decode_refs(&r["actualOriginalSourceFactReferences"]);if !live.all(&refs){continue;}refs.extend(a.refs.clone());refs.extend(b.refs.clone());let refs=canonical(refs);
            let row=json!({"actualSceneInterpretationId":wid,"actualOriginalSourceAttributedInterEventStatement":statement,
                "actualOriginalMappedProjectedEventOccurrences":[p.id,q.id],"conditionalOriginalProjectedTemporalEvidenceCompatibleWithSourceStatement":order,
                "actualOriginalSourceFactReferences":refs,"sourceReportedCauseAndProjectedOrderDoNotEstablishPhysicalCausation":true});
            let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if native_bytes.saturating_add(cost)>memory{deferred+=1;continue;}native_bytes+=cost;temporal_rows.push(row.clone());
            if order==Some(true){offer(&mut out,wid,&p.scope,atom(pred,vec![json!(p.id),json!(q.id)],negative),refs,row);}
        }
        work=work.saturating_sub(before.saturating_sub(local));
    }
    // Current selected mappings can inform a conditional world proof, but
    // persistent reusable source competence requires the same original
    // event mapping across the complete retained competing interpretations.
    for(_, (example,world_ids))in fresh{
        if acquisition_complete&&world_ids==all_world_ids&&seen.insert(example.identity.clone()){examples.push(example);}
        else{deferred+=1;}
    }
    let protected=functional_topology::protected_examples(&topology_models);
    while !examples.is_empty()&&crate::cognition::engineering::resident_bytes(&json!(examples))?.saturating_mul(2)>memory/2{
        if let Some(i)=examples.iter().position(|e|!protected.contains(&e.identity)){examples.remove(i);deferred+=1;}else{deferred+=1;break;}
    }
    out.receipt=json!({"schema":VERSION,"actualOriginalCrossModalEventMappings":mapping_rows,"actualNativeEventConceptTransferAlternatives":transfer_rows,
        "actualSourceReportedInterEventAndProjectedTemporalContext":temporal_rows,"actualRetainedSourceEventExamples":examples,"actualNativeFunctionalEventTopologyModels":topology_models,"actualNativeHeldFunctionalEventTopologyTransfers":functional_rows,
        "actualDeferredSourceEventConceptWork":deferred,"actualNoAdditionalCaptureOrPhysicalCausalTruthEstablished":true});
    Ok(out)
}
pub(super) fn roots_live(s:&Interaction)->BTreeSet<String>{if s.discourse[KEY]["schema"]!=VERSION{return BTreeSet::new();}let live=Live::new(s);retained(s,&live).into_iter().flat_map(|e|e.roots).collect()}
pub(super) fn remember(s:&mut Interaction,state:&Value){
    if state["schema"]!=VERSION{return;}
    let examples=&state["actualRetainedSourceEventExamples"];if !examples.is_array(){return;}
    if !s.discourse.is_object(){s.discourse=json!({});}
    s.discourse[KEY]=json!({"schema":VERSION,"examples":examples,"digest":fingerprint(examples),"actualNativeFunctionalEventTopologyModels":state["actualNativeFunctionalEventTopologyModels"]});
}

pub(super) fn statements(v:&Value)->Vec<String>{
    let mut out=vec![];
    for r in v["actualOriginalCrossModalEventMappings"].as_array().into_iter().flatten().filter(|r|r["actualConditionalEventMappingQualified"]==true).take(2){
        let map=&r["actualOriginalCrossModalNativeEventMapping"];let Some(p)=map["actualConditionalNativeSourceEventMeaning"].as_str()else{continue;};
        let count=map["actualOriginalSourceRoleCorrespondenceEvidence"].as_array().map_or(0,Vec::len);
        out.push(format!("The original source describes ‘{}’; its native participant roles conditionally correspond to the projected event through {count} original source role references. This is a source-grounded interpretation, not independently observed physical action.",p.replace('_'," ")));
    }
    for r in v["actualSourceReportedInterEventAndProjectedTemporalContext"].as_array().into_iter().flatten().take(2){
        let Some(p)=r["actualOriginalSourceAttributedInterEventStatement"]["predicate"].as_str()else{continue;};
        let state=if r["conditionalOriginalProjectedTemporalEvidenceCompatibleWithSourceStatement"]==true{"compatible with"}else if r["conditionalOriginalProjectedTemporalEvidenceCompatibleWithSourceStatement"]==false{"opposes"}else{"does not resolve"};
        out.push(format!("Actual projected source order {state} the original attributed inter-event relation ‘{}’. Temporal evidence does not establish physical causation.",p.replace('_'," ")));
    }
    for r in v["actualNativeEventConceptTransferAlternatives"].as_array().into_iter().flatten().filter(|r|r["conditionalNewIndependentSourceEventMeaningQualified"]==true).take(1){
        if let Some(p)=r["actualCompetingIndependentSourceEventConcepts"][0]["actualConditionalNativeEventPredicate"].as_str(){
            out.push(format!("Independent earlier source episodes support the conditional event concept ‘{}’ for the current matching projected structure. This does not establish the physical action.",p.replace('_'," ")));
        }
    }
    for r in v["actualNativeHeldFunctionalEventTopologyTransfers"].as_array().into_iter().flatten().filter(|r|r["conditionalNewIndependentSourceEventMeaningQualified"]==true){
        if let Some(p)=r["actualHeldQualifiedFunctionalEventAlternatives"][0]["actualConditionalNativeEventPredicate"].as_str(){out.push(format!("The current projected event uses an observer primitive unseen by the retained functional-source model, but its actual ordered participant correspondence matches an independently held source concept of ‘{}’. This is conditional source interpretation, not a physical action or cause.",p.replace('_'," ")));break;}
    }
    out
}
