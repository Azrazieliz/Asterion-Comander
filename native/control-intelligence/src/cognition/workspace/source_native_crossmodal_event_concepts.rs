//! Native event concepts from independently admitted source semantics and
//! actual projected source episodes. An attributed event may illuminate
//! a measured transition only when its original participants correspond in
//! the same retained source interpretation and the source explicitly links
//! the episode context. Repeated independent schemas are symbolic retained
//! competence, not a model score or an asserted physical cause.
use super::*;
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
    roots:BTreeSet<String>,pins:BTreeSet<String>,refs:Vec<SourceRef>}
fn signature(p:&Projected)->String{fingerprint(&(&p.predicate,p.roles.keys().collect::<Vec<_>>(),&p.context))}
fn example_id(e:&Example)->String{if e.projected_slots.is_empty(){fingerprint(&(&e.signature,&e.projected_predicate,&e.native_predicate,e.negative,&e.role_map,&e.context,&e.episode,&e.clock_scope,&e.roots,&e.pins,&e.refs))}else{fingerprint(&(&e.signature,&e.projected_predicate,&e.native_predicate,e.negative,&e.role_map,&e.context,&e.projected_slots,&e.episode,&e.clock_scope,&e.roots,&e.pins,&e.refs))}}
fn independent(a:&Example,b:&Example)->bool{a.episode!=b.episode&&a.clock_scope!=b.clock_scope&&a.roots.is_disjoint(&b.roots)&&a.pins.is_disjoint(&b.pins)}
fn valid_example(e:&Example,live:&Live)->bool{e.identity==example_id(e)&&!e.roots.is_empty()&&!e.pins.is_empty()&&live.all(&e.refs)}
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
struct Mapping{source_event:String,projected:String,refs:Vec<SourceRef>,roles:BTreeMap<String,String>,witness:Value,example:Example}
fn map_event(scene:&Scene,p:&Projected,f:&Value,selected:&BTreeMap<String,Vec<&Relation>>,live:&Live,work:&mut u64)->Option<Mapping>{
    if f["conditionalOriginalSourceEventFrameAnchorQualified"]!=true||f["actualUnresolvedAdditionalArgumentCount"].as_u64().unwrap_or(1)!=0||
        f["actualOriginalSourceEventFrameNotObservedPhysicalActionOrCausalFact"]!=true{return None;}
    let source_event=f["actualConditionalSourceSemanticEventId"].as_str()?;
    let predicate=f["actualOriginalAttributedEventPredicate"].as_str()?;
    let mut refs=decode_refs(&f["actualOriginalSourceFactReferences"]);
    if !live.all(&refs){return None;}
    let attributed_roots=roots(&refs).into_iter().collect::<BTreeSet<_>>();
    let linked=explicit_context(scene,p,&attributed_roots,live)?;
    refs.extend(linked.clone());refs.extend(p.refs.clone());
    let mut role_map=BTreeMap::new();let mut actual_roles=BTreeMap::new();let mut evidence=vec![];
    let mut used=BTreeSet::new();
    for arg in f["actualOriginalNativeEventArguments"].as_array()?.iter(){
        if arg["conditionalBindingQualified"]!=true||arg["actualOriginalArgumentPolarity"]==true{return None;}
        let role=arg["actualNativeSourceEventArgumentRole"].as_str()?;
        let source=arg["actualConditionalBoundSourceOccurrence"].as_str()?;
        let mut matches=vec![];
        for(p_role,target)in &p.roles{
            if *work==0{return None;}*work-=1;
            if let Some(rr)=role_reference(scene,source,target,selected,live,work){matches.push((p_role,target,rr));}
        }
        let [(projected_role,target,rr)]=matches.as_slice()else{return None;};
        if !used.insert((*target).clone())||role_map.insert(role.into(),(*projected_role).clone()).is_some(){return None;}
        actual_roles.insert(role.into(),(*target).clone());refs.extend(rr.iter().cloned());
        evidence.push(json!({"actualOriginalNativeEventRole":role,"actualOriginalAttributedSourceOccurrence":source,
            "actualOriginalProjectedEventRole":projected_role,"actualOriginalProjectedRoleOccurrence":target,
            "actualSelectedSourceRoleReferenceFacts":rr}));
    }
    if role_map.len()<2||*work==0{return None;}
    let refs=canonical(refs);
    let mut pins=p.pins.clone();for id in f["actualOriginalNativeEventArguments"].as_array().into_iter().flatten().filter_map(|r|r["actualConditionalBoundSourceOccurrence"].as_str()){
        if let Some(pin)=scene.occurrences.get(id).and_then(source_pin){pins.insert(pin);}
    }
    let mut example=Example{identity:String::new(),signature:signature(p),projected_predicate:p.predicate.clone(),native_predicate:predicate.into(),
        negative:f["actualOriginalAttributedEventPolarity"]==true,role_map,context:p.context.clone(),projected_slots:p.roles.keys().cloned().collect(),episode:p.episode.clone(),clock_scope:p.scope.clone(),
        roots:roots(&refs).into_iter().collect(),pins,refs:refs.clone()};
    example.identity=example_id(&example);
    let witness=json!({"actualOriginalAttributedEventFrame":f,"actualOriginalProjectedEventOccurrenceId":p.id,
        "actualOriginalProjectedEpisodeId":p.episode,"actualOriginalSourceRoleCorrespondenceEvidence":evidence,
        "actualOriginalIndependentEpisodeContextFacts":linked,"actualConditionalNativeSourceEventMeaning":predicate,"actualOriginalAdditionalProjectedRoleSlotsNotAttributedToSourceEvent":p.roles.keys().filter(|r|!example.role_map.values().any(|x|x==*r)).collect::<Vec<_>>(),
        "sourceStatementNotIndependentProofOfPhysicalActionOrCausalMechanism":true});
    Some(Mapping{source_event:source_event.into(),projected:p.id.clone(),refs,roles:actual_roles,witness,example})
}
/// Discover a transferable event substructure from independently retained
/// examples. A richer current event may have additional observed slots
/// or temporal neighbors without invalidating the known semantic relation.
/// All prior matching counterexamples must be considered for that exact
/// candidate pattern; a missing current context stays unresolved.
fn generalizations<'a>(p:&Projected,prior:&'a[Example],work:&mut u64,c:&AtomicBool)->Result<Option<Vec<(String,bool,BTreeMap<String,String>,Vec<&'a Example>,Value)>>,String>{
 let roots_current=roots(&p.refs).into_iter().collect::<BTreeSet<_>>();let slots=p.roles.keys().cloned().collect::<BTreeSet<_>>();let ctx=p.context.iter().cloned().collect::<BTreeSet<_>>();
 let mut eligible=Vec::new();for e in prior{stop(c)?;if *work==0{return Ok(None);}*work-=1;if e.projected_predicate==p.predicate&&e.episode!=p.episode&&e.clock_scope!=p.scope&&e.roots.is_disjoint(&roots_current)&&e.pins.is_disjoint(&p.pins)&&e.role_map.values().all(|r|slots.contains(r)){eligible.push(e);}}
 let mut out=Vec::new();let mut seen=BTreeSet::new();for i in 0..eligible.len(){for j in i+1..eligible.len(){stop(c)?;if *work==0{return Ok(None);}*work-=1;let(a,b)=(eligible[i],eligible[j]);if !independent(a,b)||a.native_predicate!=b.native_predicate||a.negative!=b.negative||a.role_map!=b.role_map{continue;}
  let x=a.context.iter().cloned().collect::<BTreeSet<_>>();let y=b.context.iter().cloned().collect::<BTreeSet<_>>();let common=x.intersection(&y).cloned().collect::<BTreeSet<_>>();if !common.is_subset(&ctx){continue;}
  let sa=if a.projected_slots.is_empty(){a.role_map.values().cloned().collect()}else{a.projected_slots.clone()};let sb=if b.projected_slots.is_empty(){b.role_map.values().cloned().collect()}else{b.projected_slots.clone()};let required=sa.intersection(&sb).cloned().collect::<BTreeSet<_>>();if !required.is_subset(&slots){continue;}
  let pattern=fingerprint(&(&required,&common,&a.native_predicate,a.negative,&a.role_map));if !seen.insert(pattern.clone()){continue;}
  let mut matches=Vec::new();let mut opposed=Vec::new();for e in &eligible{if *work==0{return Ok(None);}*work-=1;let es=if e.projected_slots.is_empty(){e.role_map.values().cloned().collect()}else{e.projected_slots.clone()};let ec=e.context.iter().cloned().collect::<BTreeSet<_>>();if !required.is_subset(&es)||!common.is_subset(&ec){continue;}if e.native_predicate==a.native_predicate&&e.negative==a.negative&&e.role_map==a.role_map{matches.push(*e);}else{opposed.push(e.identity.clone());}}
  let row=json!({"actualAcquiredOriginalEventSubstructureIdentity":pattern,"actualRequiredProjectedRoleSlots":required,"actualRequiredOriginalTemporalContext":common,"actualIndependentSourceSupportingEventExamples":matches.iter().map(|e|&e.identity).collect::<Vec<_>>(),"actualOriginalCompetingEventMeaningExamples":opposed,"actualSourceCurrentAdditionalProjectedRoles":slots.difference(&required).collect::<Vec<_>>(),"actualSourceCurrentAdditionalTemporalContext":ctx.difference(&common).collect::<Vec<_>>(),"actualSourcePatternNotPhysicalActionIdentityOrCause":true});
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
    if projected.is_empty(){out.receipt=json!({"schema":VERSION,"actualRetainedSourceEventExamples":prior});return Ok(out);}
    let frames=attributed["actualOriginalSourceMultiRoleEventFrames"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let mut examples=prior.clone();let mut seen=prior.iter().map(|e|e.identity.clone()).collect::<BTreeSet<_>>();
    let mut mapping_rows=vec![];let mut transfer_rows=vec![];let mut temporal_rows=vec![];let mut deferred=0usize;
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
        let mut mappings=Vec::<Mapping>::new();
        for f in frames.iter().filter(|f|f["actualAnchorSemanticHypothesisId"].as_str().is_some_and(|id|selected_h.contains(id))){
            for p in &projected{
                stop(c)?;if local==0{deferred+=1;break;}local-=1;
                if let Some(mapping)=map_event(scene,p,f,&selected,&live,&mut local){mappings.push(mapping);}
            }
        }
        // A single original attributed event cannot be attached to several
        // competing observed event occurrences by traversal order.
        let mut counts=BTreeMap::<String,BTreeSet<String>>::new();for m in &mappings{counts.entry(m.source_event.clone()).or_default().insert(m.projected.clone());}
        let mut projected_meanings=BTreeMap::<String,BTreeSet<String>>::new();for m in &mappings{projected_meanings.entry(m.projected.clone()).or_default().insert(fingerprint(&(&m.example.native_predicate,m.example.negative,&m.roles)));}
        let mut unique=BTreeMap::<String,Mapping>::new();let mut interpreted=BTreeSet::new();
        for m in mappings{
            let qualified=counts.get(&m.source_event).is_some_and(|v|v.len()==1)&&projected_meanings.get(&m.projected).is_some_and(|v|v.len()==1)&&local>0;
            let row=json!({"actualSceneInterpretationId":wid,"actualConditionalEventMappingQualified":qualified,"actualOriginalCrossModalNativeEventMapping":m.witness});
            let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);
            if native_bytes.saturating_add(cost)>memory{deferred+=1;continue;}
            native_bytes+=cost;mapping_rows.push(row);
            if !qualified{continue;}
            let p=index[m.projected.as_str()];
            let witness=json!({"actualNativeCrossModalOriginalEventMeaningGrounding":m.witness,"actualNativeCrossModalEventConceptExampleId":m.example.identity,"actualOriginalProjectedEventOccurrenceId":p.id,"conditionalOriginalEventMeaningNotPhysicalEvent":true});
            offer(&mut out,wid,&p.scope,atom("event_relation",vec![json!(p.id),json!(m.example.native_predicate)],m.example.negative),m.refs.clone(),witness.clone());
            for(role,target)in &m.roles{offer(&mut out,wid,&p.scope,atom("event_argument",vec![json!(p.id),json!(role),json!(target)],false),m.refs.clone(),witness.clone());}
            interpreted.insert(p.id.clone());
            fresh.entry(m.example.identity.clone()).or_insert_with(||(m.example.clone(),BTreeSet::new())).1.insert(wid.into());
            unique.insert(m.source_event.clone(),m);
        }
        // Use only *prior* independently acquired original examples, never
        // the current interpretation for both schema creation and transfer.
        for p in projected.iter().filter(|p|!interpreted.contains(&p.id)&&!projected_meanings.contains_key(&p.id)){
            if local==0{deferred+=1;break;}local-=1;
            let sig=signature(p);let Some(patterns)=generalizations(p,&prior,&mut local,c)?else{deferred+=1;break;};if patterns.is_empty(){continue;}
            let exact=patterns.iter().filter(|(_,_,_,examples,proof)|proof["actualOriginalCompetingEventMeaningExamples"].as_array().is_some_and(Vec::is_empty)&&examples.iter().filter(|e|e.signature==sig).any(|a|examples.iter().filter(|e|e.signature==sig).any(|b|independent(a,b)))).collect::<Vec<_>>();
            let chosen=if exact.is_empty(){patterns.iter().collect::<Vec<_>>()}else{exact};
            let outcomes=chosen.iter().map(|(p,n,m,_,_)|fingerprint(&(p,n,m))).collect::<BTreeSet<_>>();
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
    while !examples.is_empty()&&crate::cognition::engineering::resident_bytes(&json!(examples))?.saturating_mul(2)>memory/2{examples.remove(0);deferred+=1;}
    out.receipt=json!({"schema":VERSION,"actualOriginalCrossModalEventMappings":mapping_rows,"actualNativeEventConceptTransferAlternatives":transfer_rows,
        "actualSourceReportedInterEventAndProjectedTemporalContext":temporal_rows,"actualRetainedSourceEventExamples":examples,
        "actualDeferredSourceEventConceptWork":deferred,"actualNoAdditionalCaptureOrPhysicalCausalTruthEstablished":true});
    Ok(out)
}
pub(super) fn roots_live(s:&Interaction)->BTreeSet<String>{if s.discourse[KEY]["schema"]!=VERSION{return BTreeSet::new();}let live=Live::new(s);retained(s,&live).into_iter().flat_map(|e|e.roots).collect()}
pub(super) fn remember(s:&mut Interaction,state:&Value){
    if state["schema"]!=VERSION{return;}
    let examples=&state["actualRetainedSourceEventExamples"];if !examples.is_array(){return;}
    if !s.discourse.is_object(){s.discourse=json!({});}
    s.discourse[KEY]=json!({"schema":VERSION,"examples":examples,"digest":fingerprint(examples)});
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
    out
}
