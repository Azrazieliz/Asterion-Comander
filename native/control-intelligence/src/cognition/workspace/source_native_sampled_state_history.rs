//! Compose a sampled world history before enumerating arbitrary depiction
//! pairs. Native role correspondences, original clocks, actual signed
//! observations and missing/competing states have separate identities.
//! The compressed runs concern observed samples only, never interpolated
//! physical states or the unseen portions of a recording.
use super::*;

const VERSION:&str="asterion.control.native-original-sampled-state-history/1";
#[derive(Default)]
pub(super) struct ClockSample{refs:BTreeSet<SourceRef>,pins:BTreeSet<String>}
pub(super) type ClockRoster=BTreeMap<Scope,BTreeMap<u64,ClockSample>>;
pub(super) type SampleKey=(Scope,u64);

pub(super) fn direct_stamp(scene:&Scene,ids:&[String])->Option<(SampleKey,String,Vec<SourceRef>)>{
    let mut stamp=None;let mut raster=None;let mut refs=vec![];
    if ids.is_empty(){return None;}
    for id in ids{
        let o=scene.occurrences.get(id)?;
        let Scope::Raster{pin,..}=&o.scope else{return None;};
        if !valid_pin(pin)||raster.as_ref().is_some_and(|p|p!=pin){return None;}
        raster=Some(pin.clone());
        let r=original_frame(o)?;
        if !r.direct||r.refs.is_empty(){return None;}
        let key=(r.clock,r.ordinal);
        if stamp.as_ref().is_some_and(|s|s!=&key){return None;}
        stamp=Some(key);refs.extend(r.refs);
    }
    Some((stamp?,raster?,proof(refs)))
}

/// Build the original admitted independent sample index once. A role absent
/// from this index is not evidence that the underlying object is absent.
pub(super) fn roster(scene:&Scene,ordered:&BTreeMap<String,Vec<Ordinal>>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(ClockRoster,bool),String>{
    let mut out=ClockRoster::new();let mut resident=0u64;
    for (id,rows) in ordered{
        stop(c)?;if !charge(work,1){return Ok((out,false));}
        let Some(o)=scene.occurrences.get(id)else{continue;};let Scope::Raster{pin,..}=&o.scope else{continue;};
        if !valid_pin(pin){continue;}
        for r in rows.iter().filter(|r|r.direct&&!r.refs.is_empty()){
            if !charge(work,1){return Ok((out,false));}
            let sample=out.entry(r.clock.clone()).or_default().entry(r.ordinal).or_default();
            let cost=if sample.pins.contains(pin){0}else{384};
            let new_refs=r.refs.iter().filter(|v|!sample.refs.contains(*v)).cloned().collect::<Vec<_>>();
            resident=resident.saturating_add(cost+300u64.saturating_mul(new_refs.len()as u64));
            if resident>memory{return Ok((out,false));}
            sample.refs.extend(new_refs);sample.pins.insert(pin.clone());
        }
    }
    // The existing original recording observability catalogue includes
    // samples where every role was unlocalizable. Include those source
    // sample receipts before compressing any run.
    for ((root,_),catalogues) in role_dynamics::source_catalogue(scene){
        let clock=Scope::Clock{clock:format!("actual-original-recording-ordinal:{root}"),units:"ordinal".into()};
        for (n,v) in catalogues{
            let Some(fact)=v["sourceWitnessFactId"].as_str()else{continue;};
            let refs=n.source_facts.iter().filter(|r|matches!(r,SourceRef::OriginalFact{source_root,source_fact_id,..}if source_root==&root&&source_fact_id==fact)).cloned().collect::<Vec<_>>();
            if refs.is_empty(){continue;}
            for sample in v["actualOriginalSourceSampleOutcomes"].as_array().into_iter().flatten(){
                stop(c)?;if !charge(work,1){return Ok((out,false));}
                let (Some(t),Some(pin))=(sample["actualOriginalSourceOrdinal"].as_u64(),sample["actualOriginalSourceRasterSha256"].as_str().filter(|s|valid_pin(s)))else{continue;};
                let r=out.entry(clock.clone()).or_default().entry(t).or_default();
                let cost=if r.pins.contains(pin){0}else{384};let new_refs=refs.iter().filter(|v|!r.refs.contains(*v)).cloned().collect::<Vec<_>>();
                resident=resident.saturating_add(cost+300u64.saturating_mul(new_refs.len()as u64));
                if resident>memory{return Ok((out,false));}
                r.refs.extend(new_refs);r.pins.insert(pin.into());
            }
        }
    }
    Ok((out,true))
}

#[derive(Default)]
struct Sample<'a>{
    slots:BTreeSet<Slot>,
    pins:BTreeSet<String>,
    role_slots:BTreeSet<Vec<String>>,
    states:Vec<&'a Observation>,
    refs:Vec<SourceRef>
}
#[derive(Clone,Serialize)]
#[serde(rename_all="camelCase")]
struct Run{
    state:Option<String>,
    observation_state:String,
    first:u64,
    last:u64,
    admitted_samples:Vec<u64>,
}
fn append_run(runs:&mut Vec<Run>,time:u64,meaning:Option<String>,state:&str){
    if let Some(r)=runs.last_mut().filter(|r|r.state==meaning&&r.observation_state==state){
        r.last=time;r.admitted_samples.push(time);
    }else{
        runs.push(Run{state:meaning,observation_state:state.into(),first:time,last:time,admitted_samples:vec![time]});
    }
}
fn charge(work:&mut u64,n:u64)->bool{if *work<n{*work=0;false}else{*work-=n;true}}
fn reserve(v:&Value,resident:&mut u64,memory:u64)->Result<bool,String>{
    let n=crate::cognition::engineering::resident_bytes(v)?.saturating_mul(2);
    if resident.saturating_add(n)>memory{return Ok(false);}
    *resident+=n;Ok(true)
}
fn relation_ids(o:&Observation)->BTreeSet<String>{
    let mut r=strings(&o.witness["actualOriginalSourceRelationIds"]).into_iter().collect::<BTreeSet<_>>();
    if let Some(v)=o.witness["actualOriginalSourceRelationId"].as_str(){r.insert(v.into());}
    r
}
/// Only a full tuple's independently bound original sample may offer a
/// signed state. A projection alias is not a second time sample. Multiple
/// assignments at a time remain competing even if they yield equal values.
pub(super) fn analyze(scene:&Scene,wid:&str,key:&Key,observations:&BTreeMap<Slot,Vec<Observation>>,
        components:&BTreeMap<&str,&Component>,available:&BTreeSet<Slot>,roster:&ClockRoster,
        component_complete:bool,state_complete:bool,work:&mut u64,memory:u64,c:&AtomicBool)
    ->Result<(Vec<Value>,bool),String>{
    if observations.len()<3||key.roles.is_empty()||roster.is_empty(){return Ok((vec![],true));}
    let Some(roles)=key.roles.iter().map(|r|components.get(r.as_str()).copied().filter(|r|!r.ambiguous)).collect::<Option<Vec<_>>>()else{return Ok((vec![],false));};
    let mut refs=vec![];let mut recurrence=BTreeSet::new();
    for role in &roles{refs.extend(role.refs.clone());recurrence.extend(role.links.clone());}
    if recurrence.is_empty(){return Ok((vec![],false));}
    let mut index=BTreeMap::<SampleKey,Sample>::new();let mut complete=true;
    // The sample's original role inventory is independent of whether the
    // requested state itself was observed in that sample.
    for slot in available{
        stop(c)?;if !charge(work,1+roles.len()as u64){return Ok((vec![],false));}
        let Some(members)=roles.iter().map(|r|r.members.get(slot)).collect::<Option<Vec<_>>>()else{complete=false;continue;};
        let ids=members.iter().flat_map(|x|x.iter().cloned()).collect::<Vec<_>>();
        let Some((stamp,pin,source))=direct_stamp(scene,&ids)else{continue;};
        let p=index.entry(stamp).or_default();p.slots.insert(slot.clone());p.refs.extend(source);p.pins.insert(pin);
        if members.iter().all(|xs|xs.len()==1){p.role_slots.insert(members.iter().map(|xs|xs[0].clone()).collect());}
    }
    for (slot,rows) in observations{
        for o in rows{
            stop(c)?;if !charge(work,1+o.ids.len()as u64){return Ok((vec![],false));}
            if o.slot!=*slot||o.ids.len()!=roles.len()||o.refs.is_empty()||o.ids.iter().collect::<BTreeSet<_>>().len()!=o.ids.len(){complete=false;continue;}
            if o.ids.iter().zip(&roles).any(|(id,r)|!r.members.get(slot).is_some_and(|v|v.contains(id))){complete=false;continue;}
            let Some((stamp,pin,source))=direct_stamp(scene,&o.ids)else{continue;};
            let p=index.entry(stamp).or_default();p.slots.insert(slot.clone());p.refs.extend(source);p.pins.insert(pin);p.role_slots.insert(o.ids.clone());p.states.push(o);
        }
    }
    let mut clocks=BTreeMap::<Scope,(u64,u64,usize)>::new();
    for ((clock,t),r) in &index{if r.states.is_empty(){continue;}
        let x=clocks.entry(clock.clone()).or_insert((*t,*t,0));x.0=x.0.min(*t);x.1=x.1.max(*t);x.2+=1;
    }
    let mut output=vec![];let mut resident=0u64;
    for (clock,(first,last,count)) in clocks{
        stop(c)?;if count<3||first>=last{continue;}
        let Some(roster)=roster.get(&clock)else{complete=false;continue;};
        let original_samples=roster.range(first..=last).count();
        let mut samples=vec![];let mut runs=vec![];let mut source_refs=refs.clone();let mut relations=recurrence.clone();
        let mut qualified=0usize;let mut changes=0usize;let mut prior=None::<String>;let mut subjects=BTreeSet::new();let mut local=0u64;let mut scope_complete=true;
        for (&time,sample_roster) in roster.range(first..=last){
            stop(c)?;if !charge(work,1){scope_complete=false;break;}
            let mut meaning=None;let mut qualification="role-unlocalized-in-admitted-original-sample";
            let mut alternatives=vec![];let mut roles_at_time=BTreeSet::new();let mut sample_refs=sample_roster.refs.iter().cloned().collect::<Vec<_>>();
            if let Some(p)=index.get(&(clock.clone(),time)){
                sample_refs.extend(p.refs.clone());roles_at_time=p.role_slots.clone();
                qualification=if p.states.is_empty(){"role-conditional-state-not-observed"}else{"competing-original-state-or-role-interpretations"};
                if sample_roster.pins.len()==1&&p.pins==sample_roster.pins&&p.slots.len()==1&&p.role_slots.len()==1&&!p.states.is_empty(){
                    let states=p.states.iter().map(|o|o.state.as_str()).collect::<BTreeSet<_>>();
                    if states.len()==1&&states.first().is_some_and(|x|!matches!(*x,"unresolved"|"conditional-state-with-source-opposition")){
                        meaning=states.first().map(|x|(*x).to_owned());qualification="conditional-state-observed-at-original-sample";
                    }
                }
                for o in &p.states{
                    if !charge(work,1){scope_complete=false;break;}
                    sample_refs.extend(o.refs.clone());relations.extend(relation_ids(o));
                    alternatives.push(json!({"actualOriginalOrderedRoleOccurrences":o.ids,"actualOriginalCandidateState":o.state,"actualOriginalStateEvidenceQualification":o.qualification,"actualOriginalStateWitness":o.witness,"actualOriginalSourceFactReferences":o.refs}));
                }
                if !scope_complete{break;}
            }
            if sample_roster.pins.len()!=1{qualification="competing-original-raster-samples-at-same-clock-ordinal";}
            if let Some(value)=&meaning{
                qualified+=1;
                if prior.as_ref().is_some_and(|old|old!=value){changes+=1;}
                prior=Some(value.clone());
            }else{prior=None;}
            subjects.extend(roles_at_time.iter().flatten().cloned());
            let sample_refs=proof(sample_refs);source_refs.extend(sample_refs.clone());
            let v=json!({"actualOriginalSourceOrdinal":time,"actualOriginalAdmittedRasterPinAlternatives":sample_roster.pins,"actualOriginalConditionalRoleOccurrenceAssignments":roles_at_time,"actualCurrentSourceState":meaning,"actualSampleInterpretation":qualification,"actualOriginalStateWitnessAlternatives":alternatives,"actualOriginalSourceFactReferences":sample_refs,"actualUnobservedStateNotNegativeEvidence":true});
            if !reserve(&v,&mut local,memory/2)?{scope_complete=false;break;}
            append_run(&mut runs,time,meaning,qualification);samples.push(v);
        }
        if !scope_complete||samples.len()!=original_samples{complete=false;}
        if qualified<3||subjects.is_empty()||samples.len()<3{continue;}
        let alignment=roles.iter().map(|r|json!({"actualConditionalRoleTrajectoryComponentId":r.id,
            "actualOriginalRoleMappingDigest":fingerprint(&(&r.members.iter().collect::<Vec<_>>(),&r.links,&r.refs)),
            "actualOriginalRoleRecurrenceRelationIds":r.links})).collect::<Vec<_>>();
        let source_refs=proof(source_refs);
        let id=fingerprint(&(wid,key,&clock,&samples,&alignment,&source_refs));
        let row=json!({"schema":VERSION,"actualOriginalSampledStateHistoryId":id,"actualConditionalSceneInterpretationId":wid,
            "actualOriginalSourceStateKey":key,"actualOriginalSampledClock":clock,"actualOriginalObservedOrdinalBounds":[first,last],
            "actualOriginalAdmittedClockSampleCount":original_samples,"actualRetainedClockSampleCount":samples.len(),
            "actualOriginalResolvedConditionalSampleCount":qualified,"actualOriginalAdjacentKnownSampleStateChangeCount":changes,
            "actualOriginalSampledStateRuns":runs,"actualOriginalSampledStateWitnesses":samples,
            "actualOriginalSourceRoleTrajectoryMappings":alignment,"actualOriginalSourceRoleRecurrenceRelationIds":recurrence,
            "actualOriginalSourceStateAndRecurrenceRelationIds":relations,"actualOriginalHistoryRoleOccurrences":subjects,
            "actualOriginalSourceFactReferences":source_refs,
            "actualOriginalAdmittedSampleHistoryCompleteWithinGrant":scope_complete&&samples.len()==original_samples,
            "actualOriginalStateAndRecurrenceCollectionComplete":component_complete&&state_complete&&complete,
            "actualOnlyAdmittedOriginalSamplesNotAllPossibleInstants":true,
            "actualStateRunsNotContinuousUnobservedStateOrPhysicalCausalProof":true});
        if !reserve(&row,&mut resident,memory)?{complete=false;continue;}
        output.push(row);
    }
    Ok((output,complete))
}

/// Ground each exact consecutive known-sample run in the same common
/// native rule engine as the other source-conditioned premises. Unknown
/// samples break runs: they are never bridged as observed persistence.
pub(super) fn premises(scene:&Scene,wid:&str,rows:&[Value],grounding:&mut super::super::source_native_spatiotemporal_mechanism::Grounding,
        work:&mut u64,memory:u64,c:&AtomicBool)->Result<(),String>{
    use super::super::source_native_spatiotemporal_mechanism::Premise;
    let mut resident=0u64;
    for row in rows{
        stop(c)?;if !charge(work,1){break;}
        if row["schema"]!=VERSION||row["actualConditionalSceneInterpretationId"]!=wid||
            row["actualOriginalAdmittedSampleHistoryCompleteWithinGrant"]!=true||
            row["actualOriginalStateAndRecurrenceCollectionComplete"]!=true{continue;}
        let Some(pred)=row["actualOriginalSourceStateKey"]["predicate"].as_str()else{continue;};
        let Some(refs)=qualified_refs(&row["actualOriginalSourceFactReferences"])else{continue;};
        if strings(&row["actualOriginalSourceRoleRecurrenceRelationIds"]).iter().any(|id|!scene.relations.contains_key(id)){continue;}
        let ids=strings(&row["actualOriginalHistoryRoleOccurrences"]);if ids.is_empty()||ids.iter().any(|id|!scene.occurrences.contains_key(id)){continue;}
        let samples=row["actualOriginalSampledStateWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        let history=row["actualOriginalSampledStateRuns"].as_array().cloned().unwrap_or_default();
        let tuple=row["actualOriginalSourceStateKey"]["roles"].clone();
        let summary=super::super::atom("source_ordered_role_state_history",vec![json!(pred),tuple,row["actualOriginalSampledClock"].clone(),json!(history)],false);
        if !history.is_empty()&&summary.validate(true).is_ok(){
            let witness=json!({"actualOriginalSampledStateHistory":row,"actualOriginalSampledSequenceNotContinuousPhysicalState":true});
            if reserve(&witness,&mut resident,memory)?{
                grounding.cross.entry(wid.into()).or_default().push(Premise{atom:summary,subjects:ids.clone(),refs:refs.clone(),witness});
            }
        }
        // Exact run or adjacent change are atomic local conclusions even
        // when other samples in the overall history remain unlocalized.
        for pair in samples.windows(2){
            stop(c)?;if !charge(work,1){return Ok(());}
            let (a,b)=(&pair[0],&pair[1]);let (Some(before),Some(after))=(a["actualCurrentSourceState"].as_str(),b["actualCurrentSourceState"].as_str())else{continue;};
            let (Some(t),Some(u))=(a["actualOriginalSourceOrdinal"].as_u64(),b["actualOriginalSourceOrdinal"].as_u64())else{continue;};if t>=u{continue;}
            let (Some(x),Some(y))=(a["actualOriginalConditionalRoleOccurrenceAssignments"].as_array().filter(|v|v.len()==1),b["actualOriginalConditionalRoleOccurrenceAssignments"].as_array().filter(|v|v.len()==1))else{continue;};
            let (left,right)=(strings(&x[0]),strings(&y[0]));
            if left.is_empty()||left.len()!=right.len()||left.iter().zip(&right).any(|(a,b)|a==b){continue;}
            let subjects=left.iter().chain(&right).cloned().collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
            let witness=json!({"actualOriginalSampledStateHistoryId":row["actualOriginalSampledStateHistoryId"],"actualOriginalSampledClock":row["actualOriginalSampledClock"],"actualOriginalConsecutiveAdmittedStateSamples":[a,b],"actualOriginalSourceRoleTrajectoryMappings":row["actualOriginalSourceRoleTrajectoryMappings"],"actualOriginalSampleAdjacencyNotContinuousPhysicalState":true,"actualOriginalStateUnobservedBetweenSamples":true});
            let p=super::super::atom("source_ordered_role_state_comparison",vec![json!(pred),json!(left),json!(right),json!([before]),json!([after]),json!([t,u]),json!(if before==after{"conditional-ordered-source-state-recurrence"}else{"conditional-ordered-source-state-change"})],false);
            if p.validate(true).is_err(){continue;}
            if !reserve(&witness,&mut resident,memory)?{return Ok(());}
            grounding.cross.entry(wid.into()).or_default().push(Premise{atom:p,subjects,refs:refs.clone(),witness});
        }
    }
    Ok(())
}
