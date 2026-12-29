//! Grouped, source-disjoint multi-instance visual concept learning.
//! An original label association can distinguish source roles, but another
//! unlabelled region is not a negative semantic example. Separate source
//! groups, positive occurrences, label contrasts and actual present crop
//! scores. Retained location-ranking models keep their legacy behavior.
use super::*;

#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct ControlLabel{
    pub occurrence:String,
    pub original_text:String,
    pub refs:Vec<SourceRef>,
    target_occurrence:String,
    crop_occurrence:String,
    numerical_observation_alternatives:Vec<String>,
    crop_pin:String,
}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Calibration{
    schema:String,
    original_source_group_count:usize,
    held_positive_floor:f32,
    held_contrast_ceiling:f32,
    admission_threshold:f32,
    all_fit_source_association_scores_compatible:bool,
    exact_source_partition_digest:String,
}
const CALIBRATION:&str="asterion.control.source-group-disjoint-multi-instance-visual-role/1";

fn phrases(t:&str)->BTreeSet<String>{phrase_spans(t)}
fn disjoint_label(phrase:&str,t:&str)->bool{
    let a=terms0(phrase);let b=terms0(t);
    !a.is_empty()&&!b.is_empty()&&a.is_disjoint(&b)&&!phrases(t).contains(phrase)
}
fn same_observation(a:&Crop,b:&Crop)->bool{
    a.scope==b.scope&&a.pin==b.pin&&a.bounds==b.bounds&&a.crop_pin==b.crop_pin
}
pub(super) fn qualified(e:&Example)->bool{
    !e.controls.is_empty()&&e.controls.len()==e.control_labels.len()&&
    e.source_target_occurrence.as_ref().is_some_and(|id|!id.is_empty())&&
    e.numerical_observation_alternatives.contains(&e.positive.occurrence)&&
    phrases(&e.source_label_text).contains(&e.phrase)&&
    e.controls.iter().zip(&e.control_labels).all(|(z,l)|{
        z.model==e.positive.model&&z.root==e.positive.root&&z.crop_pin==l.crop_pin&&
        z.occurrence==l.crop_occurrence&&!l.occurrence.is_empty()&&!l.target_occurrence.is_empty()&&l.numerical_observation_alternatives.contains(&z.occurrence)&&!l.refs.is_empty()&&
        !same_observation(z,&e.positive)&&(z.scope!=e.positive.scope||iou(z.bounds,e.positive.bounds)<0.15)&&
        disjoint_label(&e.phrase,&l.original_text)
    })
}

#[derive(Clone)]
struct Anchor<'a>{crop:&'a Crop,label:String,target:String,observation_alternatives:Vec<String>,text:String,phrases:BTreeSet<String>,refs:Vec<SourceRef>}

pub(super) fn acquire(
    scene:&Scene,crops:&BTreeMap<String,Crop>,scopes:&BTreeMap<Scope,Vec<String>>,
    live:&Live,structural:&Value,work:&mut u64,memory:u64,c:&AtomicBool,
)->Result<(BTreeMap<(String,String),Vec<Example>>,Vec<String>),String>{
    let mut raw=Vec::new();
    for a in structural["actualConditionalSourceLabelRoleBindings"].as_array().into_iter().flatten(){
        if let (Some(target),Some(label))=(a["actualConditionalStructuralTargetOccurrence"].as_str(),a["actualOriginalTextOccurrence"].as_str()){
            raw.push((target.to_owned(),label.to_owned(),a["conditionalSourceLabel"].as_str().map(str::to_owned),a["actualOriginalSourceFactReferences"].clone()));
        }
    }
    for r in scene.relations.values(){
        if r.source_relation=="source-candidate-caption-panel-association"&&r.source_attributes.iter().any(|a|a["conditionalLeadingCaptionAssociation"]==true){
            raw.push((r.to.clone(),r.from.clone(),None,json!(r.source_facts)));
        }
    }
    let mut deferred=Vec::new();let mut anchors=Vec::<Anchor>::new();
    if structural["state"]=="resource-deferred"{return Ok((BTreeMap::new(),vec!["original-structural-label-inventory-deferred".into()]));}
    let blocked_scopes=structural["actualResourceDeferredOriginalLabelOccurrences"].as_array().into_iter().flatten().filter_map(Value::as_str)
        .filter_map(|id|scene.occurrences.get(id)).map(|o|o.scope.clone()).collect::<BTreeSet<_>>();
    let mut blocked_regions=BTreeMap::<Scope,Vec<[f64;4]>>::new();
    for row in structural["actualCompetingSourceLabelBindings"].as_array().into_iter().flatten(){
        for o in row["actualCompetingLabelTargetOccurrences"].as_array().into_iter().flatten().filter_map(Value::as_str).filter_map(|id|scene.occurrences.get(id)){
            if let Some(b)=o.normalized_bounds{blocked_regions.entry(o.scope.clone()).or_default().push(b);}
        }
    }
    // Complete actual anchor inventory before choosing contrasts, so a
    // later second occurrence cannot become a negative through traversal
    // order. If this inventory is incomplete, no new examples are formed.
    let mut seen=BTreeSet::new();
    for (id,label,expected,refs) in raw{
        stop(c)?;
        let (Some(target),Some(label_o))=(scene.occurrences.get(&id),scene.occurrences.get(&label))else{continue;};
        let (Some(bound),Some(ids))=(target.normalized_bounds,scopes.get(&target.scope))else{continue;};
        if blocked_scopes.contains(&target.scope)||blocked_regions.get(&target.scope).is_some_and(|v|v.iter().any(|b|iou(*b,bound)>0.15)){
            deferred.push(id);continue;
        }
        let cues=label_o.source_cues.iter().filter(|q|matches!(q.authority.as_str(),"exact-selected-serialized-source-text"|"attributed-original-document-text"|"original-document-text-geometry")&&expected.as_ref().is_none_or(|x|token(&q.text).join(" ")==*x)).collect::<Vec<_>>();
        let Some(t)=cues.first().copied()else{continue;};
        if cues.iter().any(|q|token(&q.text)!=token(&t.text)){continue;}
        if *work<ids.len() as u64{deferred.push(id);return Ok((BTreeMap::new(),deferred));}
        *work-=ids.len() as u64;
        let mut rank=ids.iter().map(|j|(iou(crops[j].bounds,bound),&crops[j])).collect::<Vec<_>>();
        rank.sort_by(|a,b|b.0.total_cmp(&a.0));
        let Some((score,p))=rank.first().copied()else{continue;};
        // Numerically identical observations at one coordinate may
        // represent distinct original role occurrences. Select the same
        // measured feature only once for fitting and preserve every
        // original occurrence alternative; the label target is explicit
        // and never reassigned by the selected numeric representative.
        // A competing *different* coordinate/content measurement remains
        // unresolved and cannot teach a role label.
        if score<0.7||rank.iter().skip(1).any(|(q,z)|!same_observation(p,z)&&score-*q<0.12){continue;}
        let equivalent=rank.iter().filter(|(_,z)|same_observation(p,z)).map(|(_,z)|*z).collect::<Vec<_>>();
        let p=equivalent.iter().copied().find(|z|z.occurrence==id).unwrap_or(p);
        let mut observation_alternatives=equivalent.iter().map(|z|z.occurrence.clone()).collect::<Vec<_>>();observation_alternatives.sort();observation_alternatives.dedup();
        let Ok(rs)=serde_json::from_value::<Vec<SourceRef>>(refs)else{continue;};
        let mut rs=rs;rs.extend(t.source_facts.clone());for z in equivalent{rs.extend(z.refs.clone());}let refs=proof(rs);
        if refs.is_empty()||!refs.iter().all(|r|live.valid(r)){continue;}
        let ps=phrases(&t.text);
        if ps.is_empty()||!seen.insert(fingerprint(&(&p.scope,p.bounds,&p.crop_pin,&id,&label,&t.text,&refs))){continue;}
        anchors.push(Anchor{crop:p,label,target:id,observation_alternatives,text:t.text.clone(),phrases:ps,refs});
    }
    let mut by_root=BTreeMap::<(&str,&str),Vec<&Anchor>>::new();
    for anchor in &anchors{by_root.entry((anchor.crop.root.as_str(),anchor.crop.model.as_str())).or_default().push(anchor);}
    let region_id=|p:&Crop|fingerprint(&(&p.scope,p.bounds,&p.crop_pin));
    let mut region_attributions=BTreeMap::<String,Vec<&Anchor>>::new();
    for a in &anchors{region_attributions.entry(region_id(a.crop)).or_default().push(a);}
    let mut groups=BTreeMap::<(String,String),Vec<Example>>::new();let mut bytes=0u64;
    for anchor in &anchors{
        stop(c)?;
        let peers=&by_root[&(anchor.crop.root.as_str(),anchor.crop.model.as_str())];
        for phrase in &anchor.phrases{
            if *work<peers.len() as u64{deferred.push(phrase.clone());continue;}
            *work-=peers.len() as u64;
            let mut controls=Vec::new();let mut labels=Vec::new();let mut seen_controls=BTreeSet::new();
            for other in peers{
                if same_observation(anchor.crop,other.crop)||other.crop.scope==anchor.crop.scope&&iou(other.crop.bounds,anchor.crop.bounds)>=0.15||
                    !disjoint_label(phrase,&other.text){continue;}
                // All admitted labels for a candidate contrast must remain
                // distinct from the learned original phrase. A region with
                // competing or matching attribution is not a negative.
                let identity=region_id(other.crop);
                if region_attributions.get(&identity).is_none_or(|rows|rows.iter().any(|z|!disjoint_label(phrase,&z.text))){continue;}
                if !seen_controls.insert(identity){continue;}
                controls.push(other.crop.clone());labels.push(ControlLabel{occurrence:other.label.clone(),original_text:other.text.clone(),refs:other.refs.clone(),target_occurrence:other.target.clone(),crop_occurrence:other.crop.occurrence.clone(),numerical_observation_alternatives:other.observation_alternatives.clone(),crop_pin:other.crop.crop_pin.clone()});
            }
            if controls.is_empty(){continue;}
            let e=Example{phrase:phrase.clone(),positive:anchor.crop.clone(),controls,source_label_occurrence:anchor.label.clone(),source_label_text:anchor.text.clone(),source_label_refs:anchor.refs.clone(),control_labels:labels,source_target_occurrence:Some(anchor.target.clone()),numerical_observation_alternatives:anchor.observation_alternatives.clone()};
            if !qualified(&e){continue;}
            let cost=crate::cognition::engineering::resident_bytes(&json!(e))?.saturating_mul(2);
            if bytes.saturating_add(cost)>memory{deferred.push(phrase.clone());continue;}bytes+=cost;
            groups.entry((phrase.clone(),anchor.crop.model.clone())).or_default().push(e);
        }
    }
    Ok((groups,deferred))
}

pub(super) fn distinct(mut rows:Vec<Example>)->Vec<Example>{
    rows.sort_by_key(|e|fingerprint(e));
    let mut seen=BTreeSet::new();
    rows.retain(|e|seen.insert(fingerprint(e)));
    rows
}

pub(super) type Identity=BTreeSet<(u8,String)>;
fn crop_keys(x:&Crop)->Identity{
    let mut keys=BTreeSet::from([(0,x.root.clone()),(1,x.pin.clone()),(2,x.crop_pin.clone())]);
    keys.extend(x.refs.iter().map(|r|(0,ref_root(r).into())));
    keys
}
fn keys(e:&Example)->Identity{
    let mut out=crop_keys(&e.positive);
    for z in &e.controls{out.extend(crop_keys(z));}
    out.extend(example_refs(e).map(|r|(0,ref_root(r).into())));
    out
}
pub(super) fn training_identity(m:&Model)->Identity{m.examples.iter().flat_map(keys).collect()}
pub(super) fn new_crop(x:&Crop,training:&Identity)->bool{crop_keys(x).is_disjoint(training)}

// Connected components of original source/root/content identity.
// Transitive overlap must not split a held source across fit and evaluation.
fn root(parent:&mut[usize],mut i:usize)->usize{
    while parent[i]!=i{parent[i]=parent[parent[i]];i=parent[i];}i
}
pub(super) fn partition(rows:&[Example])->Vec<Vec<usize>>{
    let mut parent=(0..rows.len()).collect::<Vec<_>>();
    let mut seen=BTreeMap::<(u8,String),usize>::new();
    for (i,e) in rows.iter().enumerate(){
        for key in keys(e){
            if let Some(&j)=seen.get(&key){
                let a=root(&mut parent,i);let b=root(&mut parent,j);if a!=b{parent[a.max(b)]=a.min(b);}
            }else{seen.insert(key,i);}
        }
    }
    let mut result=BTreeMap::<usize,Vec<usize>>::new();
    for i in 0..rows.len(){result.entry(root(&mut parent,i)).or_default().push(i);}
    result.into_values().collect()
}
pub(super) fn work_cost(rows:&[Example],groups:&[Vec<usize>])->u64{
    let observations=rows.iter().map(|r|(r.controls.len() as u64).saturating_add(1)).fold(0u64,u64::saturating_add);
    observations.saturating_mul((groups.len() as u64).saturating_add(2)).saturating_mul(6)
}
fn width(channel:u8)->usize{if channel>=3{896}else{384}}
fn train(rows:&[Example],groups:&[Vec<usize>],omit:&BTreeSet<usize>,channel:u8,c:&AtomicBool)->Result<Vec<f32>,String>{
    let n=width(channel);let mut w=vec![0.;n];let mut sources=0;
    for (gi,group) in groups.iter().enumerate(){
        if omit.contains(&gi){continue;}stop(c)?;
        let mut sw=vec![0.;n];let mut positives=BTreeSet::new();
        for &idx in group{
            let r=&rows[idx];
            if r.positive.feature.len()<n||r.controls.iter().any(|z|z.feature.len()<n){return Ok(vec![]);}
            // Avoid counting repeated annotation/observer copies as
            // separate positive weight. Distinct locations remain distinct.
            let key=fingerprint(&(&r.positive.scope,r.positive.bounds,&r.positive.crop_pin));
            if !positives.insert(key){continue;}
            for (j,&x) in r.positive.feature.iter().take(n).enumerate(){
                if channel==0&&j>=96||channel==1&&j<96||channel==3&&j<384{continue;}
                let mean=r.controls.iter().map(|z|z.feature[j]).sum::<f32>()/r.controls.len()as f32;
                sw[j]+=x-mean;
            }
        }
        if positives.is_empty(){continue;}
        sources+=1;
        for (x,y) in w.iter_mut().zip(sw){*x+=y/(positives.len() as f32);}
    }
    if sources==0||w.iter().any(|x|!x.is_finite())||w.iter().all(|x|x.abs()<1e-8){return Ok(vec![]);}
    norm(&mut w);Ok(w)
}
fn scores(w:&[f32],e:&Example)->Option<(f32,f32)>{
    if e.positive.feature.len()<w.len()||e.controls.iter().any(|z|z.feature.len()<w.len()){return None;}
    let p=score(&e.positive.feature,w);
    let r=e.controls.iter().map(|z|score(&z.feature,w)).fold(f32::NEG_INFINITY,f32::max);
    (p.is_finite()&&r.is_finite()).then_some((p,r))
}
pub(super) fn model_shape(m:&Model)->bool{
    let Some(cal)=&m.calibration else{return true;};
    cal.schema==CALIBRATION&&cal.original_source_group_count>=3&&
    cal.original_source_group_count==partition(&m.examples).len()&&
    m.examples.iter().all(qualified)&&
    cal.held_contrast_ceiling.is_finite()&&cal.held_positive_floor.is_finite()&&cal.admission_threshold.is_finite()&&
    cal.held_contrast_ceiling<cal.admission_threshold&&cal.admission_threshold<cal.held_positive_floor&&
    cal.all_fit_source_association_scores_compatible&&
    cal.exact_source_partition_digest==fingerprint(&partition(&m.examples))
}
pub(super) fn candidate(rows:&[Example],groups:&[Vec<usize>],channel:u8,c:&AtomicBool)->Result<Option<Model>,String>{
    if groups.len()<3||!rows.iter().all(qualified){return Ok(None);}
    let mut held=Vec::new();let mut floor=f32::INFINITY;let mut ceiling=f32::NEG_INFINITY;let mut least=f32::INFINITY;let mut mean=0.;
    for (gi,group) in groups.iter().enumerate(){
        stop(c)?;
        let w=train(rows,groups,&BTreeSet::from([gi]),channel,c)?;
        if w.is_empty(){return Ok(None);}
        let mut group_floor=f32::INFINITY;let mut group_ceiling=f32::NEG_INFINITY;let mut group_margin=0.;
        let mut receipts=Vec::new();
        for &idx in group{
            let e=&rows[idx];let Some((p,r))=scores(&w,e)else{return Ok(None);};
            if p<=r{return Ok(None);}
            group_floor=group_floor.min(p);group_ceiling=group_ceiling.max(r);group_margin+=p-r;least=least.min(p-r);
            receipts.push(json!({"actualHeldSourceRoot":e.positive.root,"actualHeldSourceRasterPin":e.positive.pin,"actualHeldOriginalCropPin":e.positive.crop_pin,"actualHeldOriginalCropOccurrence":e.positive.occurrence,"actualHeldOriginalLabelOccurrence":e.source_label_occurrence,"actualHeldOriginalLabelTargetOccurrence":e.source_target_occurrence,"actualHeldNumericallyEquivalentOriginalObservations":e.numerical_observation_alternatives,"actualHeldPositiveScore":p,"actualHeldDistinctAttributedContrastCeiling":r,"actualHeldExplicitContrastLabels":e.control_labels}));
        }
        floor=floor.min(group_floor);ceiling=ceiling.max(group_ceiling);mean+=group_margin/group.len() as f32;
        held.push(json!({"actualHeldSourceGroupOrdinal":gi,"actualHeldOriginalPositiveOccurrences":receipts,"actualHeldSourceGroupPositiveFloor":group_floor,"actualHeldSourceGroupContrastCeiling":group_ceiling,"actualEntireConnectedOriginalSourceGroupExcludedFromFit":true}));
    }
    if ceiling>=floor{return Ok(None);}
    // Scores from separately held source groups must admit one genuinely
    // shared separator. Merely ranking first within each picture cannot
    // justify a multi-instance detector in a new, unlabeled scene.
    let threshold=ceiling+(floor-ceiling)*0.5;
    let w=train(rows,groups,&BTreeSet::new(),channel,c)?;
    if w.is_empty()||rows.iter().any(|e|scores(&w,e).is_none_or(|(p,r)|p<threshold||r>=threshold)){return Ok(None);}
    let cal=Calibration{schema:CALIBRATION.into(),original_source_group_count:groups.len(),held_positive_floor:floor,held_contrast_ceiling:ceiling,admission_threshold:threshold,all_fit_source_association_scores_compatible:true,exact_source_partition_digest:fingerprint(&groups)};
    let mut m=Model{id:String::new(),phrase:rows[0].phrase.clone(),encoder:rows[0].positive.model.clone(),channel,direction:w,examples:rows.to_vec(),held,minimum_margin:least,mean_margin:mean/groups.len() as f32,calibration:Some(cal)};
    m.id=model_id(&m);Ok(Some(m))
}
pub(super) fn competitive_successor(old:Option<&Model>,next:&Model,rows:&[Example],groups:&[Vec<usize>],c:&AtomicBool)->Result<(bool,Value),String>{
    let Some(old)=old else{return Ok((true,json!({"actualFirstSourceGroupDisjointCalibratedModel":true})));};
    let prior=training_identity(old);
    let novel=groups.iter().enumerate().filter(|(_,indices)|indices.iter().all(|&i|keys(&rows[i]).is_disjoint(&prior))).map(|(i,_)|i).collect::<BTreeSet<_>>();
    if novel.is_empty(){return Ok((false,json!({"actualNewIndependentOriginalSourceGroupAvailable":false}))); }
    let challenger=train(rows,groups,&novel,next.channel,c)?;
    if challenger.is_empty(){return Ok((false,Value::Null));}
    let mut old_margin=f32::INFINITY;let mut next_margin=f32::INFINITY;
    for &gi in &novel{for &idx in &groups[gi]{stop(c)?;let e=&rows[idx];let Some((a,b))=scores(&old.direction,e)else{return Ok((false,Value::Null));};let Some((p,r))=scores(&challenger,e)else{return Ok((false,Value::Null));};old_margin=old_margin.min(a-b);next_margin=next_margin.min(p-r);}}
    // Even legacy relative location associations remain preserved, rather
    // than quietly declaring an old retained model obsolete. Independent
    // corrected labels are necessary for the new multi-instance behavior.
    let preserve=old.examples.iter().all(|e|scores(&next.direction,e).zip(scores(&old.direction,e)).is_some_and(|((p,r),(a,b))|p-r>0.&&p-r>=a-b-0.00001))
        &&old.calibration.as_ref().is_none_or(|_|old.examples.iter().all(|e|scores(&next.direction,e).is_some_and(|(p,r)|next.calibration.as_ref().is_some_and(|z|p>=z.admission_threshold&&r<z.admission_threshold))));
    let accept=preserve&&next_margin>0.&&next_margin>=old_margin&&next.minimum_margin>=old.minimum_margin&&next.mean_margin>=old.mean_margin&&
        (old.calibration.is_none()||next_margin>old_margin||next.mean_margin>old.mean_margin||next.calibration.as_ref().zip(old.calibration.as_ref()).is_some_and(|(a,b)|a.original_source_group_count>b.original_source_group_count));
    Ok((accept,json!({"actualNewIndependentOriginalSourceGroupOrdinals":novel,"actualPriorMinimumNewSourceAssociationMargin":old_margin,"actualSuccessorMinimumNewSourceAssociationMarginWithoutNewSourceFit":next_margin,"actualPriorOriginalAssociationsPreserved":preserve,"actualRecoveryPredecessorRetainedWhenSuccessorAdmitted":true})))
}

// The actual common scene receives *all* separately admitted original
// occurrence ids, including those sharing a numerical observation. The
// native projection individuation mechanism, not equal image data or
// winning class scores, determines compatible same/distinct interpretations.
pub(super) fn recognize<'a>(cal:&Calibration,rank:&[(f32,&'a String)],crops:&BTreeMap<String,Crop>)->Vec<(&'a String,f32,Value)>{
    let mut out=Vec::new();let mut groups=BTreeMap::<String,Vec<&String>>::new();
    for (_,id) in rank{
        let x=&crops[*id];let key=fingerprint(&(&x.scope,x.bounds,&x.crop_pin));groups.entry(key).or_default().push(*id);
    }
    for (v,id) in rank{
        if !v.is_finite()||*v<cal.admission_threshold{continue;}
        let x=&crops[*id];
        let key=fingerprint(&(&x.scope,x.bounds,&x.crop_pin));
        out.push((*id,*v-cal.admission_threshold,json!({"actualPerOccurrenceCalibratedSourceAssociationScore":v,"actualHeldOriginalSourcePositiveFloor":cal.held_positive_floor,"actualHeldOriginalAttributedContrastCeiling":cal.held_contrast_ceiling,"actualSourceDisjointInstanceAdmissionThreshold":cal.admission_threshold,"actualOtherOccurrencesNeedNotLoseRoleAssociation":true,"actualOriginalSourceCropOccurrenceIdentity":id,
            "actualOriginalNumericallyEquivalentObservationOccurrences":groups.get(&key),"actualEqualSourceCropDataDoesNotEstablishSameOrDistinctProjectedRoleIdentity":true,"actualPhysicalClassOrObjectCountEstablished":false})));
    }
    out
}
