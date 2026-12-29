//! Contrastive native world mechanisms from actual original state histories.
//! Arbitrary signed source state predicates, their ordered role positions,
//! explicit alternative transitions and original recording identity are
//! retained. Discovery/held groups are disjoint by original source identity
//! and source-frame pins, selected before considering outcomes. Neither
//! repeated chronology nor an observational contrast proves physical cause.
use super::*;

const VERSION:&str="asterion.control.native-original-contrastive-transition-mechanisms/1";
type ClockKey=(String,String,Scope);
#[derive(Clone)]struct SourceGroup{original:String,pins:BTreeSet<String>,members:BTreeSet<(String,String)>,refs:Vec<SourceRef>}
#[derive(Clone)]struct Groups{by_fact:BTreeMap<(String,String),String>,groups:BTreeMap<String,SourceGroup>,complete:bool}

fn charge(work:&mut u64)->bool{if *work==0{false}else{*work-=1;true}}
fn strings(v:&Value)->Option<Vec<String>>{v.as_array()?.iter().map(|x|x.as_str().map(str::to_owned)).collect()}
fn source_groups(s:&Interaction,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Groups,String>{
    let mut groups=Vec::<SourceGroup>::new();let facts=Facts::new(s);let mut complete=true;let mut bytes=0u64;
    'sources:for(root,rows)in s.evidence.original_visual_facts(){
        for f in rows{
            stop(c)?;if f.atom.negative||f.epistemic!=Epistemic::Hypothesis||!f.valid.contains(s.time)||f.sources.len()!=1||f.sources[0]!=root||f.atom.arguments.first().and_then(Value::as_str)!=Some(root){continue;}
            let (body,highres)=match f.atom.predicate.as_str(){"recording_semantic_scene_narrative"=>(f.atom.arguments.get(2),false),"recording_source_scene_continuity"=>(f.atom.arguments.get(1),false),"recording_highres_projected_scene_context"=>(f.atom.arguments.get(1),true),_=>continue};
            let Some(body)=body else{continue;};let Some(id)=body["originalSourceId"].as_str().filter(|v|!v.is_empty())else{complete=false;continue;};let mut pins=BTreeSet::new();
            if highres{
                for v in body["actualOriginalToDerivedSourceFrameProjections"].as_array().into_iter().flatten(){if !charge(work){complete=false;break 'sources;}if let Some(pin)=v["actualOriginalHighResolutionRasterSha256"].as_str().filter(|x|valid_pin(x)){pins.insert(pin.to_owned());}}
            }else{
                for v in body["actualSourceFramePins"].as_array().into_iter().flatten(){if !charge(work){complete=false;break 'sources;}if let Some(pin)=v["rasterSha256"].as_str().filter(|x|valid_pin(x)){pins.insert(pin.to_owned());}}
                if pins.is_empty(){for epoch in body["sourceIndependentDiscoveryEpochs"].as_array().into_iter().flatten(){for v in epoch["actualTemporalNarrative"]["actualSourceFramePins"].as_array().into_iter().flatten(){if !charge(work){complete=false;break 'sources;}if let Some(pin)=v["rasterSha256"].as_str().filter(|x|valid_pin(x)){pins.insert(pin.to_owned());}}}}
            }
            if pins.is_empty(){complete=false;continue;}let refs=facts.refs([f.id.clone()],&BTreeSet::from([root.to_owned()]));if refs.is_empty(){complete=false;continue;}
            let extent=(pins.len()as u64).saturating_mul(256).saturating_add(1024);if bytes.saturating_add(extent)>memory{complete=false;continue;}bytes+=extent;let row=SourceGroup{original:id.into(),pins,members:BTreeSet::from([(root.to_owned(),f.id.clone())]),refs};
            groups.push(row);
        }
    }
    // Union by declared original source identity OR shared original raster,
    // including transitively overlapping source fragments. Do not count
    // derived tracker epochs or multiple copies as independent evidence.
    let mut p=(0..groups.len()).collect::<Vec<_>>();fn find(p:&mut[usize],i:usize)->usize{if p[i]!=i{let n=p[i];let root=find(p,n);p[i]=root;}p[i]}
    let mut identity=BTreeMap::<String,usize>::new();let mut pin_index=BTreeMap::<String,usize>::new();
    for(i,g)in groups.iter().enumerate(){stop(c)?;if let Some(j)=identity.insert(g.original.clone(),i){let(a,b)=(find(&mut p,i),find(&mut p,j));p[a]=b;}for pin in &g.pins{if let Some(j)=pin_index.insert(pin.clone(),i){let(a,b)=(find(&mut p,i),find(&mut p,j));p[a]=b;}}}
    let mut merged=BTreeMap::<usize,SourceGroup>::new();let mut originals=BTreeMap::<usize,BTreeSet<String>>::new();
    for(i,g)in groups.into_iter().enumerate(){let n=find(&mut p,i);originals.entry(n).or_default().insert(g.original.clone());match merged.get_mut(&n){Some(v)=>{v.pins.extend(g.pins);v.members.extend(g.members);v.refs.extend(g.refs);},None=>{merged.insert(n,g);}}}
    let mut out=Groups{by_fact:BTreeMap::new(),groups:BTreeMap::new(),complete};
    for(n,mut g)in merged{g.refs=proof(g.refs);let id=fingerprint(&(&originals[&n],&g.pins,&g.members));for f in &g.members{out.by_fact.insert(f.clone(),id.clone());}out.groups.insert(id,g);}
    Ok(out)
}

#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct StateType{predicate:String,literal:String,authority:String}
#[derive(Clone)]struct State{typ:StateType,value:String,ids:Vec<String>,refs:Vec<SourceRef>,witness:Value}
#[derive(Clone)]struct Frame{root:String,fact:String,ordinal:u64,pin:String,ids:Vec<String>}
#[derive(Clone)]struct Transition{key:ClockKey,group:String,roles:Vec<String>,before:State,after:State,first:Frame,last:Frame,refs:Vec<SourceRef>,receipt:String}
fn exact_frame(scene:&Scene,ids:&[String])->Option<Frame>{
    let first=scene.occurrences.get(ids.first()?)?;let f=original_recording_frame(first).filter(|f|f.tracked)?;
    if ids.iter().collect::<BTreeSet<_>>().len()!=ids.len(){return None;}
    if !ids.iter().all(|id|scene.occurrences.get(id).is_some_and(|o|o.source_root==first.source_root&&original_recording_frame(o).is_some_and(|v|v.tracked&&v.fact==f.fact&&v.ordinal==f.ordinal&&v.pin==f.pin))){return None;}
    Some(Frame{root:first.source_root.clone(),fact:f.fact.into(),ordinal:f.ordinal,pin:f.pin.into(),ids:ids.to_vec()})
}
fn original_state(scene:&Scene,typ:&StateType,v:&Value)->Option<State>{
    if v["actualUniqueOrderedSourceRoleAssignment"]!=true{return None;}
    let ids=strings(&v["actualOriginalSourceCorrespondingRoleOccurrences"])?;let rows=v["actualAdmittedSourceStateAlternatives"].as_array().filter(|r|!r.is_empty())?;
    let mut values=BTreeSet::new();let mut refs=vec![];let mut authority=BTreeSet::new();let mut valid_rows=vec![];
    for r in rows{
        let text=r["actualConditionalSourceState"].as_str().filter(|x|!matches!(*x,"unresolved"|"conditional-state-with-source-opposition"))?;
        let source=r["actualSourceQualification"].as_str()?;let w=&r["actualOriginalSourceStateWitness"];
        if strings(&r["actualOriginalStateEvidenceOccurrenceIds"]).as_deref()!=Some(ids.as_slice()){return None;}
        let p=read_refs(&r["actualOriginalSourceFactReferences"]);if p.is_empty(){return None;}
        // Direct current source observation or actual original attributed
        // proposition only. Do not select predictions/learned outputs as
        // their own independent supervision or substitute a guessed state.
        let kind=match source{
            "measured-projected-source-geometry-not-view-invariant-physical-motion"|"qualified-native-original-observer-relative-source-state-not-physical-fact"=>{
                let relation=scene.relations.get(w["actualOriginalSourceRelationId"].as_str()?)?;
                if !ids.contains(&relation.from)||!ids.contains(&relation.to)||relation.source_facts.is_empty()||!relation.source_facts.iter().all(|x|p.contains(x)){return None;}
                let reverse=ids.first()==Some(&relation.to);
                if source.starts_with("measured-"){
                    let(p,state)=super::super::source_native_multiview_state_trajectory::geometry(relation,reverse)?;
                    if typ.predicate!=p||!typ.literal.is_empty()||text!=state{return None;}"direct-original-projected-state"
                }else{let meaning=observed_relation_meaning(scene,relation)?;if meaning.cross_scope||typ.predicate!=meaning.state_family||!typ.literal.is_empty()||text!=(if reverse{meaning.reverse_state}else{meaning.forward_state}){return None;}"qualified-original-observer-relative-state"}
            },
            "original-source-attributed-semantic-relation"=>{
                let h=scene.hypotheses.iter().find(|h|w["actualConditionalOriginalSourceSemanticHypothesisId"]==h.id)?;
                if h.status!=Status::Attributed||h.prior_transfer_id.is_some()||!h.conditional_reference_relations.is_empty()||!h.model_source_evidence_relations.is_empty()||!h.counter_relations.is_empty()||h.subjects!=ids||typ.predicate!=h.predicate||!typ.literal.is_empty()||text!=(if h.negative{"negative"}else{"positive"})||h.source_facts.is_empty()||!h.source_facts.iter().all(|f|p.contains(f)){return None;}"original-source-attributed-semantic-state"
            },
            "source-attributed-property-context-not-physical-class"=>{
                if ids.len()!=1||w["actualCurrentSourcePropertyRoleOccurrenceId"]!=ids[0]||w["actualOriginalAttributedSourceSubjectOccurrenceId"]!=ids[0]||w["actualSourceStatementConditionalOrModal"]==true||!w["actualRequiredCrossSourceRoleReferenceRelations"].as_array().is_some_and(Vec::is_empty){return None;}
                if w["actualSourceAttributedNativePredicate"]!=typ.predicate||w["actualSourceAttributedNativeClassOrRoleLiteral"].as_str().unwrap_or("")!=typ.literal||text!=(if w["actualSourceAttributedNativeNegativePolarity"]==true{"negative"}else{"positive"}){return None;}
                let link=scene.relations.get(w["actualOriginalSourceClassOrPropertyClaimRelationId"].as_str()?)?;
                if link.status!=Status::Attributed||link.from!=ids[0]||link.source_facts.is_empty()||!link.source_facts.iter().all(|f|p.contains(f)){return None;}"original-source-attributed-property-state"
            },
            _=>return None,
        };
        authority.insert(kind);values.insert(text.to_owned());refs.extend(p);valid_rows.push(r);
    }
    if values.len()!=1||authority.len()!=1{return None;}let mut typ=typ.clone();typ.authority=authority.first()?.to_string();
    Some(State{typ,value:values.first()?.clone(),ids,refs:proof(refs),witness:json!(valid_rows)})
}

#[derive(Clone)]struct LocalComponent{members:BTreeSet<String>,links:Vec<String>,uncertain:bool}
fn local_components(world:&Value)->BTreeMap<String,LocalComponent>{
    let mut out=BTreeMap::new();for row in world["actualConditionalSourceRoleTrajectoryComponents"].as_array().into_iter().flatten(){
        let Some(id)=row["actualConditionalSourceRoleTrajectoryComponentId"].as_str()else{continue;};let Some(links)=strings(&row["actualAllConditionalSourceRoleRecurrenceWitnessIds"])else{continue;};
        let members=row["actualCorrespondingOriginalDepictionSlots"].as_array().into_iter().flatten().flat_map(|x|x["actualOriginalSourceOccurrenceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect();
        out.insert(id.into(),LocalComponent{members,links,uncertain:row["actualCompetingSameDepictionRoleReferences"]!=false});
    }out
}
#[derive(Clone)]struct LocalConnections{groups:BTreeMap<String,usize>,refs:Vec<SourceRef>}
fn local_role_connection(scene:&Scene,comp:&LocalComponent,comp_id:&str,first:&str,last:&str,frame:&Frame,refs:&[SourceRef],cache:&mut BTreeMap<(String,String,String),LocalConnections>,work:&mut u64,c:&AtomicBool)->Result<bool,String>{
    if comp.uncertain||!comp.members.contains(first)||!comp.members.contains(last)||first==last{return Ok(false);}
    let k=(comp_id.to_owned(),frame.root.clone(),frame.fact.clone());
    if !cache.contains_key(&k){
        let mut adj=BTreeMap::<String,Vec<String>>::new();let mut local_refs=vec![];
        for id in &comp.links{
            stop(c)?;if !charge(work){return Ok(false);}let Some(r)=scene.relations.get(id)else{continue;};
            if r.relation!=RelationKind::RoleRecurrence||r.source_facts.is_empty()||
                !matches!(r.source_relation.as_str(),"source-conditional-native-adjacent-original-track-role-recurrence"|"source-conditional-native-held-shared-sample-role-correspondence"|"source-conditional-native-held-invariant-cross-epoch-role-recurrence"|"source-conditional-native-direct-highres-structure-role-reobservation")||
                ![&r.from,&r.to].into_iter().all(|id|comp.members.contains(id)&&scene.occurrences.get(id).is_some_and(|o|o.source_root==frame.root&&original_recording_frame(o).is_some_and(|f|f.tracked&&f.fact==frame.fact))){continue;}
            adj.entry(r.from.clone()).or_default().push(r.to.clone());adj.entry(r.to.clone()).or_default().push(r.from.clone());local_refs.extend(r.source_facts.clone());
        }
        let mut groups=BTreeMap::new();let mut group=0usize;
        for start in adj.keys(){if groups.contains_key(start){continue;}let mut q=VecDeque::from([start.clone()]);groups.insert(start.clone(),group);
            while let Some(at)=q.pop_front(){stop(c)?;for to in adj.get(&at).into_iter().flatten(){if !charge(work){return Ok(false);}if !groups.contains_key(to){groups.insert(to.clone(),group);q.push_back(to.clone());}}}group+=1;
        }
        cache.insert(k.clone(),LocalConnections{groups,refs:proof(local_refs)});
    }
    let g=&cache[&k];Ok(!g.refs.is_empty()&&g.refs.iter().all(|r|refs.contains(r))&&g.groups.get(first).zip(g.groups.get(last)).is_some_and(|(a,b)|a==b))
}
fn transitions(scene:&Scene,world:&Value,groups:&Groups,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Transition>,bool),String>{
    let components=local_components(world);let mut cache=BTreeMap::new();let mut output=vec![];let mut bytes=0u64;let mut complete=true;let mut seen=BTreeSet::new();
    for row in world["actualNativeMultiviewSourceStateComparisons"].as_array().into_iter().flatten(){
        stop(c)?;if !charge(work){complete=false;break;}
        if row["actualSourceRoleCorrespondenceCompleteForAdmittedWorld"]!=true||row["actualOrderedSourceRoleCorrespondenceUniqueForBothDepictions"]!=true||row["actualStateObservationInventoryCompleteForAdmittedWorld"]!=true{complete=false;continue;}
        let key=&row["actualSourceStateKey"];let (Some(predicate),Some(literal),Some(roles))=(key["predicate"].as_str(),key["literal"].as_str(),strings(&key["roles"]))else{continue;};
        // Literal value lists need not be mutually exclusive; exact signed
        // propositions and direct states are the only observation types.
        if roles.is_empty()||roles.iter().collect::<BTreeSet<_>>().len()!=roles.len()||literal=="actual-source-attributed-literal-values"{continue;}
        let order=&row["actualSourceDepictionOrderEvidence"];
        let (old,new,clocks,reverse)=match order["actualSourceOrderInterpretation"].as_str(){
            Some("first-original-source-recording-ordinal-earlier")=>(&row["actualOriginalFirstSourceDepictionState"],&row["actualOriginalSecondSourceDepictionState"],&order["actualFirstEarlierRecordingOrderWitnesses"],false),
            Some("second-original-source-recording-ordinal-earlier")=>(&row["actualOriginalSecondSourceDepictionState"],&row["actualOriginalFirstSourceDepictionState"],&order["actualSecondEarlierRecordingOrderWitnesses"],true),_=>continue};
        let typ=StateType{predicate:predicate.into(),literal:literal.into(),authority:String::new()};
        let (Some(before),Some(after))=(original_state(scene,&typ,old),original_state(scene,&typ,new))else{continue;};
        if before.typ!=after.typ||before.ids.len()!=roles.len()||after.ids.len()!=roles.len(){continue;}
        let (Some(first),Some(last))=(exact_frame(scene,&before.ids),exact_frame(scene,&after.ids))else{continue;};
        if first.root!=last.root||first.fact!=last.fact||first.ordinal>=last.ordinal||first.pin==last.pin{continue;}
        let Some(group)=groups.by_fact.get(&(first.root.clone(),first.fact.clone()))else{continue;};
        if !groups.groups.get(group).is_some_and(|g|g.pins.contains(&first.pin)&&g.pins.contains(&last.pin)){continue;}
        let exact_clocks=clocks.as_array().into_iter().flatten().filter(|w|w["actualAllRoleOccurrencesShareOriginalSourceOrderWitness"]==true).filter_map(|w|{
            let clock:Scope=serde_json::from_value(w["actualOriginalSourceClock"].clone()).ok()?;
            let a=w["actualFirstAndSecondOriginalSourceOrdinals"][usize::from(reverse)].as_u64()?;let b=w["actualFirstAndSecondOriginalSourceOrdinals"][usize::from(!reverse)].as_u64()?;
            (a==first.ordinal&&b==last.ordinal&&matches!(&clock,Scope::Clock{clock,units}if clock==&format!("actual-original-recording-ordinal:{}",first.root)&&units=="ordinal")).then_some(clock)
        }).collect::<BTreeSet<_>>();
        if exact_clocks.len()!=1{continue;}let clock=exact_clocks.first().unwrap().clone();
        let refs=proof(read_refs(&row["actualOriginalSourceFactReferences"]));if refs.is_empty()||before.refs.iter().chain(&after.refs).any(|p|!refs.contains(p)){continue;}
        let mut connected=true;for ((id,a),b) in roles.iter().zip(&first.ids).zip(&last.ids){let Some(comp)=components.get(id)else{connected=false;break;};if !local_role_connection(scene,comp,id,a,b,&first,&refs,&mut cache,work,c)?{connected=false;break;}}
        if !connected{if *work==0{complete=false;break;}continue;}
        let receipt=fingerprint(row);let identity=fingerprint(&(&roles,&before.typ,&before.value,&after.value,&first.root,&first.fact,first.ordinal,last.ordinal,&before.ids,&after.ids));
        if !seen.insert(identity){continue;}
        let cost=crate::cognition::engineering::resident_bytes(&json!([&before.witness,&after.witness,&refs]))?.saturating_mul(2).saturating_add(1024);
        if bytes.saturating_add(cost)>memory{complete=false;continue;}bytes+=cost;
        output.push(Transition{key:(first.root.clone(),first.fact.clone(),clock),group:group.clone(),roles,before,after,first,last,refs,receipt});
    }
    Ok((output,complete))
}

#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct Pattern{antecedent:StateType,consequence:StateType,antecedent_before:String,consequence_before:String,partitions:Vec<usize>,antecedent_arity:usize}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]struct Stratum{key:ClockKey,roles:Vec<String>,durations:[u64;2]}
#[derive(Clone)]struct Sample{pattern:Pattern,stratum:Stratum,group:String,treatment:String,outcome:String,earlier:usize,later:usize}
fn pattern_for(a:&Transition,b_roles:&[String],b_state:&State,b_frame:&Frame)->Option<(Pattern,Vec<String>)>{
    if a.first.root!=b_frame.root||a.first.fact!=b_frame.fact||a.last.ordinal!=b_frame.ordinal||a.last.pin!=b_frame.pin||a.before.typ==b_state.typ&&a.roles.as_slice()==b_roles{return None;}
    let mut positions=BTreeMap::<&str,(usize,&str)>::new();let mut partition=vec![];let mut shared=false;
    for (role,id) in a.roles.iter().zip(&a.after.ids).chain(b_roles.iter().zip(&b_state.ids)){
        if let Some((i,old))=positions.get(role.as_str()){if *old!=id{return None;}partition.push(*i);shared=true;}
        else{let i=positions.len();positions.insert(role,(i,id));partition.push(i);}
    }
    if !shared{return None;}
    if positions.values().map(|(_,id)|*id).collect::<BTreeSet<_>>().len()!=positions.len(){return None;}
    let mut roles=vec![String::new();positions.len()];for (r,(i,_))in positions{roles[i]=r.to_owned();}
    let p=Pattern{antecedent:a.before.typ.clone(),consequence:b_state.typ.clone(),antecedent_before:a.before.value.clone(),consequence_before:b_state.value.clone(),partitions:partition,antecedent_arity:a.roles.len()};
    Some((p,roles))
}
fn joined_pattern(a:&Transition,b:&Transition)->Option<(Pattern,Stratum)>{
    if a.key!=b.key||a.group!=b.group||a.first.pin==b.last.pin{return None;}
    let(p,roles)=pattern_for(a,&b.roles,&b.before,&b.first)?;
    let stratum=Stratum{key:a.key.clone(),roles,durations:[a.last.ordinal-a.first.ordinal,b.last.ordinal-b.first.ordinal]};
    Some((p,stratum))
}
fn sample_rows(transitions:&[Transition],work:&mut u64,memory:u64,c:&AtomicBool)->Result<(BTreeMap<Pattern,Vec<Sample>>,bool),String>{
    let mut starting=BTreeMap::<(ClockKey,u64,String),Vec<usize>>::new();
    for(i,t)in transitions.iter().enumerate(){for id in &t.roles{starting.entry((t.key.clone(),t.first.ordinal,id.clone())).or_default().push(i);}}
    let mut out=BTreeMap::<Pattern,Vec<Sample>>::new();let mut bytes=0u64;let mut complete=true;
    'outer:for(i,a)in transitions.iter().enumerate(){let mut candidates=BTreeSet::new();for role in &a.roles{candidates.extend(starting.get(&(a.key.clone(),a.last.ordinal,role.clone())).into_iter().flatten().copied());}
        for j in candidates{stop(c)?;if !charge(work){complete=false;break 'outer;}let b=&transitions[j];let Some((p,stratum))=joined_pattern(a,b)else{continue;};
            let sample=Sample{pattern:p.clone(),stratum,group:a.group.clone(),treatment:a.after.value.clone(),outcome:b.after.value.clone(),earlier:i,later:j};
            let size=crate::cognition::engineering::resident_bytes(&json!([&p,&sample.stratum.roles,&sample.treatment,&sample.outcome]))?.saturating_mul(2).saturating_add(512);
            if bytes.saturating_add(size)>memory{complete=false;continue;}bytes+=size;
            out.entry(p).or_default().push(sample);
        }
    }
    Ok((out,complete))
}
fn sample_window(s:&Sample,ts:&[Transition])->[u64;3]{let(a,b)=(&ts[s.earlier],&ts[s.later]);[a.first.ordinal,a.last.ordinal,b.last.ordinal]}
fn independent_windows(a:&Sample,b:&Sample,ts:&[Transition])->bool{
    let x=sample_window(a,ts);let y=sample_window(b,ts);
    if !(x[2]<y[0]||y[2]<x[0]){return false;}
    let pins=|s:&Sample|[ts[s.earlier].first.pin.as_str(),ts[s.earlier].last.pin.as_str(),ts[s.later].last.pin.as_str()];
    pins(a).iter().all(|p|!pins(b).contains(p))
}
fn sample_receipt(s:&Sample,ts:&[Transition])->Value{
    let(a,b)=(&ts[s.earlier],&ts[s.later]);
    json!({"actualIndependentOriginalRecordingGroup":s.group,"actualOriginalSourceRoot":a.first.root,"actualOriginalSourceFactId":a.first.fact,
        "actualOriginalSourceClock":a.key.2,"actualOriginalThreeSourceOrdinals":sample_window(s,ts),"actualThreeOriginalRasterPins":[a.first.pin,a.last.pin,b.last.pin],
        "actualOriginalOrderedAntecedentRoleOccurrences":[a.before.ids,a.after.ids],"actualOriginalOrderedConsequenceRoleOccurrences":[b.before.ids,b.after.ids],
        "actualOriginalSharedIntermediateRolePartition":s.pattern.partitions,"actualExactSourceStateComparisonReceipts":[a.receipt,b.receipt],
        "actualOriginalAntecedentStateBeforeAndAfter":[a.before.value,a.after.value],"actualOriginalConsequenceStateBeforeAndAfter":[b.before.value,b.after.value],
        "actualIndependentOriginalAntecedentStateWitnesses":[a.before.witness,a.after.witness],"actualIndependentOriginalConsequenceStateWitnesses":[b.before.witness,b.after.witness],
        "actualOriginalSourceFactReferences":proof(a.refs.iter().chain(&b.refs).cloned().collect()),
        "chronologyAndObservedAlternativeNotPhysicalInterventionOrCause":true})
}
#[derive(Default)]struct Comparison{support:Vec<(usize,usize)>,opposition:Vec<(usize,usize)>,contrasts:usize,complete:bool}
fn compare_group(samples:&[Sample],indices:&[usize],ts:&[Transition],treatment:&str,outcome:&str,work:&mut u64,c:&AtomicBool)->Result<Comparison,String>{
    let mut out=Comparison{complete:true,..Comparison::default()};
    'pairs:for &i in indices{let a=&samples[i];if a.treatment!=treatment{continue;}for &j in indices{stop(c)?;if !charge(work){out.complete=false;break 'pairs;}let b=&samples[j];
        if b.treatment==treatment||a.stratum!=b.stratum||!independent_windows(a,b,ts){continue;}
        out.contrasts+=1;
        if a.outcome==outcome&&b.outcome!=outcome{out.support.push((i,j));}else{out.opposition.push((i,j));}
    }}
    Ok(out)
}
fn group_proof(gid:&str,ids:&[usize],comparison:&Comparison,samples:&[Sample],ts:&[Transition],groups:&Groups,memory:u64)->Result<(Value,bool),String>{
    let mut support=vec![];let mut opposition=vec![];let mut bytes=0u64;let mut complete=comparison.complete;
    for (pairs,out) in [(&comparison.support,&mut support),(&comparison.opposition,&mut opposition)]{
        for (i,j)in pairs{let(a,b)=(&samples[*i],&samples[*j]);let row=json!({"actualTreatedSourceObservation":sample_receipt(a,ts),"actualExplicitAlternativeAntecedentAndObservedOutcome":sample_receipt(b,ts),"actualSameOriginalRoleTracksAndSamplingIntervals":true,"actualDisjointOriginalSampleWindows":true,"observationalContrastNotAssignedIntervention":true});
            let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if bytes.saturating_add(cost)>memory{complete=false;continue;}bytes+=cost;out.push(row);}
    }
    let group=&groups.groups[gid];
    Ok((json!({"actualIndependentOriginalRecordingGroup":gid,"actualOriginalRecordingFactMembers":group.members,
        "actualOriginalGroupSourceFactReferences":group.refs,"actualOriginalGroupRasterInventoryDigest":fingerprint(&group.pins),
        "actualObservedCandidateWindowCount":ids.len(),"actualSameRoleMatchedContrastCount":comparison.contrasts,
        "actualSupportingExplicitContrastCount":comparison.support.len(),"actualOpposingExplicitContrastCount":comparison.opposition.len(),
        "actualSupportingOriginalMatchedContrasts":support,"actualOpposingOriginalMatchedContrasts":opposition,
        "actualIndependentCurrentGroupComparisonComplete":complete,"actualUnobservedAlternativeNotCountedAsNegative":true}),complete))
}

fn exact_goal_context(s:&Interaction,prepared:&Value,objective:&str)->bool{
    prepared["schema"]=="asterion.control.prepared-original-native-source-goal-scopes/1"&&prepared["actualOriginalObjectiveSource"]==s.source&&prepared["actualOriginalObjectiveSha256"]==asterion_store::persistence::hash(objective.as_bytes())&&
    prepared["actualOriginalSourceNativeClauseScopes"].as_array().into_iter().flatten().any(|r|{
        let span=&r["actualOriginalObjectiveSpan"];let(Some(a),Some(b),Some(text))=(span[0].as_u64().and_then(|x|usize::try_from(x).ok()),span[1].as_u64().and_then(|x|usize::try_from(x).ok()),r["actualOriginalObjectiveClause"].as_str())else{return false;};
        objective.get(a..b)==Some(text)&&r["actualOriginalObjectiveClauseSha256"]==asterion_store::persistence::hash(text.as_bytes())&&
            r["actualNativeOperationCandidateWitnesses"].as_array().into_iter().flatten().any(|w|matches!(w["operationId"].as_str(),Some("source-meaning-and-uncertainty"|"source-topological-consequence"|"source-group-comparison"|"source-overview")))
    })
}
fn relevant(p:&Pattern,goals:&[Atom],current:&[Atom],context:bool)->bool{
    context||goals.iter().chain(current).any(|a|[&p.antecedent,&p.consequence].into_iter().any(|t|a.predicate==t.predicate||crate::cognition::workspace::visual_context_graph::source_observation_relation_semantics::state_predicates(&t.predicate).iter().any(|q|*q==a.predicate.as_str())))
}
fn source_sample_refs(s:&Sample,ts:&[Transition])->Vec<SourceRef>{proof(ts[s.earlier].refs.iter().chain(&ts[s.later].refs).cloned().collect())}
fn exact_profile_refs(proof_rows:&[Value])->Vec<SourceRef>{
    let mut refs=vec![];
    for g in proof_rows{if g["actualSameRoleMatchedContrastCount"].as_u64().unwrap_or(0)>0{refs.extend(read_refs(&g["actualOriginalGroupSourceFactReferences"]));}for pair in g["actualSupportingOriginalMatchedContrasts"].as_array().into_iter().flatten().chain(g["actualOpposingOriginalMatchedContrasts"].as_array().into_iter().flatten()){
        for k in ["actualTreatedSourceObservation","actualExplicitAlternativeAntecedentAndObservedOutcome"]{refs.extend(read_refs(&pair[k]["actualOriginalSourceFactReferences"]));}
    }}proof(refs)
}
fn premise_from_observed(sample:&Sample,ts:&[Transition],profile:&Value,refs:&[SourceRef],held:bool,qualified:bool)->Option<Premise>{
    let(a,b)=(&ts[sample.earlier],&ts[sample.later]);let mut facts=refs.to_vec();facts.extend(source_sample_refs(sample,ts));
    let mut subjects=a.before.ids.iter().chain(&a.after.ids).chain(&b.before.ids).chain(&b.after.ids).cloned().collect::<Vec<_>>();subjects.sort();subjects.dedup();
    let atom=atom(if qualified{"source_original_contrastive_state_transition_association"}else{"source_original_contrastive_state_transition_candidate"},vec![json!(a.before.ids),json!(a.after.ids),json!(b.before.ids),json!(b.after.ids),json!([a.before.typ.predicate,a.before.typ.literal,a.before.value,a.after.value]),json!([b.before.typ.predicate,b.before.typ.literal,b.before.value,b.after.value])],false);
    if atom.validate(true).is_err(){return None;}
    Some(Premise{atom,subjects,refs:proof(facts),witness:json!({"actualIndependentlyComparedNativeOriginalContrastiveMechanismId":profile["actualConditionalNativeOriginalContrastiveMechanismId"],"actualExactIndependentlyComparedNativeOriginalContrastiveMechanismDigest":fingerprint(profile),"actualIndependentDiscoveryAndHeldGroupIds":[profile["actualDiscoveryGroupsWithSupportingObservedContrast"],profile["actualHeldGroupsWithSupportingObservedContrast"]],"actualOriginalSourceContrastEpisode":sample_receipt(sample,ts),"actualSourceEpisodeWasInSeparatelyHeldGroup":held,"actualCompleteIndependentSourceDiscriminationQualified":qualified,"actualOriginalOpposingSourceGroups":profile["actualGroupsWithExplicitOpposingContrast"],"observationalContrastDoesNotProvePhysicalCausality":true})})
}
/// Return a conditionally predicted state only for a separately observed
/// original source group not used in either fitted or held support. A
/// current competing observed later state remains evidence, not something
/// the rule is allowed to override. No unobserved outcome is asserted.
fn opportunities(pattern:&Pattern,treatment:&str,outcome:&str,ts:&[Transition],used:&BTreeSet<String>,profile:&Value,refs:&[SourceRef],work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Value>,Vec<Premise>,bool),String>{
    let mut baselines=BTreeMap::<(ClockKey,u64,String),Vec<(usize,bool)>>::new();
    for(i,t)in ts.iter().enumerate(){if t.before.typ!=pattern.consequence{continue;}for role in &t.roles{if t.before.value==pattern.consequence_before{baselines.entry((t.key.clone(),t.first.ordinal,role.clone())).or_default().push((i,false));}if t.after.value==pattern.consequence_before{baselines.entry((t.key.clone(),t.last.ordinal,role.clone())).or_default().push((i,true));}}}
    let mut rows=vec![];let mut premises=vec![];let mut seen=BTreeSet::new();let mut bytes=0u64;let mut complete=true;
    'targets:for a in ts.iter().filter(|a|a.before.typ==pattern.antecedent&&a.before.value==pattern.antecedent_before&&a.after.value==treatment&&!used.contains(&a.group)){
        for role in &a.roles{for &(i,after) in baselines.get(&(a.key.clone(),a.last.ordinal,role.clone())).into_iter().flatten(){
            stop(c)?;if !charge(work){complete=false;break 'targets;}let b=&ts[i];let (state,frame)=if after{(&b.after,&b.last)}else{(&b.before,&b.first)};
            let Some((p,_))=pattern_for(a,&b.roles,state,frame)else{continue;};if &p!=pattern{continue;}
            let key=fingerprint(&(&a.receipt,&b.roles,&state.ids,&state.value,&a.group,outcome));if !seen.insert(key.clone()){continue;}
            // A later original observation may already constrain the
            // consequence. Keep all actually admitted alternatives; do
            // not re-label known contrary evidence as a future forecast.
            let mut observed=vec![];for t in ts.iter().filter(|t|t.key==a.key&&t.roles==b.roles&&t.before.typ==state.typ&&t.first.ordinal==frame.ordinal&&t.first.pin==frame.pin&&t.before.ids==state.ids){
                if !charge(work){complete=false;break 'targets;}observed.push(json!({"actualLaterOriginalSourceOrdinal":t.last.ordinal,"actualOriginalLaterRasterPin":t.last.pin,"actualObservedSourceState":t.after.value,"actualObservedOriginalStateFactReferences":t.after.refs,"actualExactNativeStateTransitionReceiptDigest":t.receipt}));
            }
            let mut facts=refs.to_vec();facts.extend(a.refs.clone());facts.extend(state.refs.clone());for r in &observed{facts.extend(read_refs(&r["actualObservedOriginalStateFactReferences"]));}let facts=proof(facts);
            let row=json!({"actualConditionalOriginalTransitionOpportunityId":key,"actualCurrentUnfittedOriginalRecordingGroup":a.group,"actualCurrentOriginalAntecedentRoleOccurrences":[a.before.ids,a.after.ids],"actualCurrentOriginalConsequenceRoleOccurrences":state.ids,
                "actualCurrentOriginalEarlierAndMiddleOrdinals":[a.first.ordinal,a.last.ordinal],"actualCurrentOriginalEarlierAndMiddleRasterPins":[a.first.pin,a.last.pin],
                "actualCurrentOriginalAntecedentType":a.before.typ,"actualCurrentOriginalAntecedentStateBeforeAndAfter":[a.before.value,a.after.value],"actualCurrentOriginalConsequenceBaselineType":state.typ,"actualCurrentOriginalConsequenceBaselineState":state.value,
                "actualOriginalGoalQualifiedMechanismProfileId":profile["actualConditionalNativeOriginalContrastiveMechanismId"],"actualConditionallyPredictedLaterSourceState":outcome,"actualAdmittedLaterSourceStateAlternatives":observed,
                "actualLaterSourceStateUnobserved":observed.is_empty(),"actualAnyObservedLaterStateOpposesPredictedPattern":observed.iter().any(|r|r["actualObservedSourceState"]!=outcome),
                "actualIndependentOriginalSourceFactReferences":facts,"conditionalForecastNotFutureObservedStateOrPhysicalEffect":true});
            let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if bytes.saturating_add(cost)>memory{complete=false;continue;}bytes+=cost;
            if observed.is_empty(){
                let mut subjects=a.before.ids.iter().chain(&a.after.ids).chain(&state.ids).cloned().collect::<Vec<_>>();subjects.sort();subjects.dedup();
                let atom=atom("source_original_conditional_transition_mechanism_prediction",vec![json!(a.before.ids),json!(a.after.ids),json!(state.ids),json!([a.before.typ.predicate,a.before.typ.literal,a.before.value,a.after.value]),json!([state.typ.predicate,state.typ.literal,state.value,outcome])],false);
                if atom.validate(true).is_ok(){premises.push(Premise{atom,subjects,refs:facts,witness:json!({"actualIndependentNativeContrastiveMechanismId":profile["actualConditionalNativeOriginalContrastiveMechanismId"],"actualExactIndependentNativeContrastiveMechanismDigest":fingerprint(profile),"actualIndependentDiscoveryAndHeldGroupIds":[profile["actualDiscoveryGroupsWithSupportingObservedContrast"],profile["actualHeldGroupsWithSupportingObservedContrast"]],"actualCurrentOriginalSourceBoundOpportunity":row,"actualUnobservedConsequenceNotAsserted":true})});}
            }
            rows.push(row);
        }}
    }
    Ok((rows,premises,complete))
}

pub(in super::super) fn analyze(scene:&Scene,s:&Interaction,trajectory:&Value,goals:&[Atom],current:&[Atom],prepared:&Value,objective:&str,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Value,Vec<(String,Premise)>),String>{
    if memory<8192||*work==0{return Ok((Value::Null,vec![]));}
    let worlds=trajectory["actualConditionalMultiviewSourceStateTrajectoryWorlds"].as_array().filter(|w|!w.is_empty());
    let Some(worlds)=worlds else{return Ok((Value::Null,vec![]));};
    let mut group_work=(*work/5).max(1);*work=work.saturating_sub(group_work);
    let groups=source_groups(s,&mut group_work,memory/5,c)?;*work=work.saturating_add(group_work);
    if groups.groups.len()<2{return Ok((Value::Null,vec![]));}
    let context=exact_goal_context(s,prepared,objective);
    let mut receipts=vec![];let mut premises=vec![];let mut bytes=0u64;let mut premise_bytes=0u64;let mut complete=groups.complete;
    'worlds:for w in worlds{
        stop(c)?;if *work==0{complete=false;break;}let Some(wid)=w["actualConditionalSceneInterpretationId"].as_str()else{continue;};
        let mut state_work=(*work/3).max(1).min(*work);*work=work.saturating_sub(state_work);
        let (ts,t_complete)=transitions(scene,w,&groups,&mut state_work,memory/3,c)?;*work=work.saturating_add(state_work);if !t_complete{complete=false;}
        let mut sample_work=(*work/3).max(1).min(*work);*work=work.saturating_sub(sample_work);
        let (samples,s_complete)=sample_rows(&ts,&mut sample_work,memory/4,c)?;*work=work.saturating_add(sample_work);if !s_complete{complete=false;}
        let mut patterns=samples.into_iter().collect::<Vec<_>>();patterns.sort_by_key(|(p,_)|std::cmp::Reverse(relevant(p,goals,current,context)));
        for (pattern,rows) in patterns{
            stop(c)?;if !relevant(&pattern,goals,current,context){continue;}if *work==0{complete=false;break 'worlds;}
            let mut by_group=BTreeMap::<String,Vec<usize>>::new();
            for(i,sample)in rows.iter().enumerate(){by_group.entry(sample.group.clone()).or_default().push(i);}
            if by_group.len()<2{continue;}
            // Fixed group partition precedes inspection of response values.
            // Every alternate source group is reserved for held checking,
            // not selected according to whether it supports a candidate.
            let fit=by_group.keys().enumerate().filter(|(i,_)|i%2==0).map(|(_,g)|g.clone()).collect::<BTreeSet<_>>();
            let held=by_group.keys().filter(|g|!fit.contains(*g)).cloned().collect::<BTreeSet<_>>();
            let candidates=fit.iter().flat_map(|g|by_group[g].iter()).filter_map(|&i|{let s=&rows[i];(s.treatment!=pattern.antecedent_before&&s.outcome!=pattern.consequence_before).then(||(s.treatment.clone(),s.outcome.clone()))}).collect::<BTreeSet<_>>();
            for(treatment,outcome)in candidates{
                stop(c)?;if *work==0{complete=false;break 'worlds;}
                let mut fit_proofs=vec![];let mut held_proofs=vec![];let mut supports_fit=BTreeSet::new();let mut supports_held=BTreeSet::new();let mut oppositions=BTreeSet::new();let mut used=BTreeSet::new();let mut held_samples=vec![];let mut fit_samples=vec![];let mut all_examined=true;
                for g in fit.iter().chain(held.iter()){
                    let cmp=compare_group(&rows,&by_group[g],&ts,&treatment,&outcome,work,c)?;all_examined&=cmp.complete;
                    if !cmp.opposition.is_empty(){oppositions.insert(g.clone());}
                    let discovery=fit.contains(g);
                    if !cmp.support.is_empty(){if discovery{supports_fit.insert(g.clone());fit_samples.extend(cmp.support.iter().map(|p|p.0));}else{supports_held.insert(g.clone());held_samples.extend(cmp.support.iter().map(|p|p.0));}}
                    if cmp.contrasts>0{used.insert(g.clone());}
                    let (r,retained)=group_proof(g,&by_group[g],&cmp,&rows,&ts,&groups,memory/16)?;
                    all_examined&=retained;
                    if discovery{fit_proofs.push(r);}else{held_proofs.push(r);}
                    if *work==0{all_examined=false;break;}
                }
                if supports_fit.is_empty(){if !all_examined{complete=false;}continue;}
                let trajectory_complete=trajectory["actualResourceDeferredTrajectoryComparisons"].as_u64().unwrap_or(0)==0&&w["actualSourceRoleCorrespondenceGraphComplete"]==true&&w["actualOriginalSourceStateInventoryComplete"]==true;
                let held_discrimination=!supports_held.is_empty()&&oppositions.is_empty()&&all_examined&&groups.complete&&t_complete&&s_complete&&trajectory_complete;
                let id=fingerprint(&(wid,&pattern,&fit,&held,&treatment,&outcome));
                let refs=proof(exact_profile_refs(&fit_proofs).into_iter().chain(exact_profile_refs(&held_proofs)).collect());
                let profile=json!({"actualConditionalNativeOriginalContrastiveMechanismId":id,"actualConditionalSceneInterpretationId":wid,
                    "actualOriginalSourceStateTransitionPattern":pattern,"actualConditionalAntecedentAfterState":treatment,"actualConditionalConsequenceAfterState":outcome,
                    "actualFitGroupsSelectedBeforeOutcomeComparison":fit,"actualSeparatelyHeldGroupsSelectedBeforeOutcomeComparison":held,
                    "actualDiscoveryOriginalMatchedSourceContrastEvidence":fit_proofs,"actualHeldOriginalMatchedSourceContrastEvidence":held_proofs,
                    "actualDiscoveryGroupsWithSupportingObservedContrast":supports_fit,"actualHeldGroupsWithSupportingObservedContrast":supports_held,"actualGroupsWithExplicitOpposingContrast":oppositions,
                    "actualSourceGroupCandidateInventoryCompleteWithinGrant":all_examined&&groups.complete&&t_complete&&s_complete&&trajectory_complete,
                    "conditionalObservedTransitionDiscriminationAcrossIndependentOriginalSources":held_discrimination,
                    "actualOriginalCurrentTypedOrAcquiredGoalRelevant":true,"actualOriginalSourceFactReferences":refs,
                    "actualAlternativePhysicalProcessesAndUnmeasuredConfoundersRemain":true,"physicalCausationOrControlledInterventionEstablished":false});
                let size=crate::cognition::engineering::resident_bytes(&profile)?.saturating_mul(2);
                if bytes.saturating_add(size)>memory/2{complete=false;continue;}bytes+=size;
                let mut current_opportunities=vec![];
                // Even a partially established observational mechanism
                // remains a native source candidate, not an asserted causal
                // fact. The stronger conditional association is reserved for
                // independently held and complete unopposed discrimination.
                if !refs.is_empty(){
                    let mut unique=BTreeSet::new();
                    for (i,is_held) in held_samples.into_iter().map(|i|(i,true)).chain(fit_samples.into_iter().map(|i|(i,false))){
                        if !unique.insert(i){continue;}if !charge(work){complete=false;break;}
                        if let Some(p)=premise_from_observed(&rows[i],&ts,&profile,&refs,is_held,held_discrimination&&is_held){
                            let cost=crate::cognition::engineering::resident_bytes(&p.witness)?.saturating_add(crate::cognition::engineering::resident_bytes(&json!(p.refs))?).saturating_mul(2);
                            if premise_bytes.saturating_add(cost)<=memory/4{premise_bytes+=cost;premises.push((wid.to_owned(),p));}else{complete=false;}
                        }
                    }
                }
                if held_discrimination&&!refs.is_empty(){
                    // Reserve *all* discovery and held input groups, even
                    // those with no established contrast; an unfitted source
                    // opportunity must be independently original.
                    used.extend(fit.iter().chain(&held).cloned());
                    let(o,p,done)=opportunities(&pattern,&treatment,&outcome,&ts,&used,&profile,&refs,work,memory.saturating_sub(bytes)/3,c)?;
                    complete&=done;current_opportunities=o;for p in p{let cost=crate::cognition::engineering::resident_bytes(&p.witness)?.saturating_add(crate::cognition::engineering::resident_bytes(&json!(p.refs))?).saturating_mul(2);if premise_bytes.saturating_add(cost)<=memory/4{premise_bytes+=cost;premises.push((wid.to_owned(),p));}else{complete=false;}}
                }else{complete&=all_examined;}
                let opportunity_cost=crate::cognition::engineering::resident_bytes(&json!(current_opportunities))?.saturating_mul(2);if bytes.saturating_add(opportunity_cost)>memory/2{complete=false;current_opportunities.clear();}else{bytes+=opportunity_cost;}receipts.push(json!({"actualOriginalContrastiveStateTransitionMechanism":profile,"actualCurrentOriginalOtherSourceConditionedOpportunities":current_opportunities}));
            }
        }
    }
    if receipts.is_empty()&&complete{return Ok((Value::Null,premises));}
    Ok((json!({"schema":VERSION,"actualOriginalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),
        "actualOriginalNativeContrastiveStateTransitionMechanisms":receipts,"actualSourceTransitionComparisonCompleteWithinGrant":complete,
        "actualOriginalIdentityAndSharedRasterSourceGroupingApplied":true,"originalSourceGroupIndependenceLimitedToDeclaredOriginalIdentityAndExactRasterOverlap":true,"actualNoInferredOutcomeAsIndependentObservation":true,
        "physicalCauseOrFutureOutcomeEstablished":false}),premises))
}

pub(super) fn statements(receipt:&Value)->Vec<String>{
    if receipt["schema"]!=VERSION{return vec![];}let mut out=vec![];
    for row in receipt["actualOriginalNativeContrastiveStateTransitionMechanisms"].as_array().into_iter().flatten(){
        let r=&row["actualOriginalContrastiveStateTransitionMechanism"];let p=&r["actualOriginalSourceStateTransitionPattern"];
        if r["actualOriginalCurrentTypedOrAcquiredGoalRelevant"]!=true{continue;}let(Some(a),Some(b),Some(x),Some(y))=(p["antecedent"]["predicate"].as_str(),p["consequence"]["predicate"].as_str(),r["actualConditionalAntecedentAfterState"].as_str(),r["actualConditionalConsequenceAfterState"].as_str())else{continue;};
        let fit=r["actualDiscoveryGroupsWithSupportingObservedContrast"].as_array().map_or(0,Vec::len);let held=r["actualHeldGroupsWithSupportingObservedContrast"].as_array().map_or(0,Vec::len);let opposed=r["actualGroupsWithExplicitOpposingContrast"].as_array().map_or(0,Vec::len);
        out.push(format!("In the matching original source-state contexts, transitions of ‘{}’ to ‘{x}’ were followed by ‘{}’ to ‘{y}’ in source contrasts supported by {fit} discovery and {held} separately held original-source recording groups; {opposed} groups contain explicit opposing contrasts. These comparisons use actual alternative states of the same role tracks, not unobserved events, and do not establish physical cause.",a.replace('_'," "),b.replace('_'," ")));
        if row["actualCurrentOriginalOtherSourceConditionedOpportunities"].as_array().into_iter().flatten().any(|p|p["actualLaterSourceStateUnobserved"]==true){out.push(format!("A separately observed, unfitted source context meets the same antecedent and baseline conditions. ‘{y}’ is a conditional later-state candidate there; its actual outcome remains unobserved."));}
    }
    if receipt["actualSourceTransitionComparisonCompleteWithinGrant"]==false{out.push("Some original transition alternatives remain unexamined or unresolved. Missing observations were not counted as counterexamples or confirmation.".into());}out
}
