//! Exact source-bound referring expressions for native question answering.
//! A displayed concept name is not an occurrence identity. Distinguish the
//! original projections by witnessed spatial/structural context and source
//! depiction; retain stable occurrence handles when semantic references or
//! aliases remain unresolved. Never infer physical identity from names.
use super::*;
use std::collections::VecDeque;

fn pin(s:&str)->bool{s.len()==64&&s.bytes().all(|v|v.is_ascii_hexdigit())}
fn exact_surface(t:&str)->String{t.split_whitespace().collect::<Vec<_>>().join(" ")}
fn opaque(t:&str)->bool{
    let t=t.trim();
    t.chars().count()==1&&t.chars().all(char::is_alphanumeric)||
    t.split_whitespace().any(|w|w.chars().any(|c|c.is_numeric()||matches!(c,'_'|'/'|'#'|':'|'+'|'−'))||
        w.chars().any(char::is_uppercase)&&w.contains('-'))
}
pub(super) fn name_key(t:&str)->String{if opaque(t){format!("original-designator:{}",exact_surface(t))}else{format!("descriptive-name:{}",norm(t))}}
pub(super) fn same_name(a:&str,b:&str)->bool{
    if exact_surface(a)==exact_surface(b){true}else if opaque(a)||opaque(b){false}else{norm(a)==norm(b)}
}
pub(super) fn exact_name_match(a:&str,b:&str)->bool{
    if exact_surface(a)==exact_surface(b){return true;}
    if !same_name(a,b){return false;}
    // An uppercase alphabetic designation can also be typography. Its
    // case-folded form is descriptive evidence, not an exact ID match.
    let upper=|s:&str|s.chars().any(char::is_uppercase)&&!s.chars().any(char::is_lowercase);
    !(upper(a)||upper(b))
}
fn refs(o:&Value)->Vec<Value>{o["sourceFacts"].as_array().cloned().unwrap_or_default()}
fn combined_refs(mut x:Vec<Value>,more:impl IntoIterator<Item=Value>)->Vec<Value>{x.extend(more);let indexed=x.into_iter().map(|r|(digest(&r),r)).collect::<BTreeMap<_,_>>();indexed.into_values().collect()}
fn scoped(o:&Value)->String{digest(&o["scope"])}
fn selected_worlds<'a>(all:&'a BTreeSet<String>,current:&'a BTreeSet<String>)->&'a BTreeSet<String>{if current.is_empty(){all}else{current}}
fn key_pair(a:&str,b:&str)->(String,String){if a<=b{(a.into(),b.into())}else{(b.into(),a.into())}}
fn current_projection_pin(o:&Value)->Option<&str>{(o["scope"]["kind"]=="raster").then(||o["scope"]["pin"].as_str().filter(|v|pin(v))).flatten()}
fn recording_marker(o:&Value)->Option<&Value>{
    let p=current_projection_pin(o)?;
    for attr in o["sourceAttributes"].as_array().into_iter().flatten(){
        let g=&attr["actualOriginalGraphProjectionGeometry"];let m=&g["actualConditionalNativeOriginalRoleSampleProjection"];
        if m["actualSourceRoot"]!=o["sourceRoot"]||m["actualSourceNode"]!=o["sourceNode"]||m["actualOriginalSourceRasterSha256"]!=p||m["actualCurrentOriginalSampleNeverInterpolated"]!=true||m["physicalObjectExtentIdentityOrMotionEstablished"]!=false||m["actualOriginalSourceOrdinal"].as_u64().is_none(){continue;}
        if o["sourceFacts"].as_array().into_iter().flatten().any(|f|f["sourceRoot"]==o["sourceRoot"]&&f["sourceFactId"]==m["actualOriginalSourceFactId"]){return Some(m);}
    }None
}
fn complete_scope(scene:&Value,o:&Value)->bool{
    if scene["actualOriginalSourceSceneResourceProjectionIncomplete"]==true{return false;}
    let admission=&scene["actualAdaptiveOriginalSourceAdmission"];let pending=admission["actualResourceDeferredOriginalGraphNodes"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    if admission["actualResourceDeferredOriginalGraphProjectionCount"].as_u64().unwrap_or(0)>pending.len()as u64||pending.iter().any(|m|m["actualSourceRoot"]==o["sourceRoot"]){return false;}
    let artifact=&admission["actualAdaptiveOriginalArtifactProjection"];let coord=o["scope"]["coordinates"].as_str();
    if let Some(coord)=coord{let groups=artifact["referenceCursor"]["scopeCursors"].as_array().into_iter().flatten().filter(|x|x["scope"]==coord).collect::<Vec<_>>();
        if !groups.is_empty()&&groups.iter().any(|x|x["actualRemainingObservationCount"].as_u64().unwrap_or(1)>0){return false;}
    }
    true
}

pub(super) struct Index{
    original:BTreeMap<String,BTreeSet<String>>,
    selected:BTreeMap<(String,String),BTreeSet<String>>,
    exact_alias:BTreeMap<(String,String),BTreeSet<String>>,alias_proofs:BTreeMap<((String,String),String),Value>,
    conditional_recurring:BTreeMap<(String,String),String>,
    participants:BTreeSet<String>,handles:BTreeMap<String,String>,
    adjacent:BTreeMap<String,Vec<String>>,
    complete:bool,proof_complete:bool,worlds:BTreeSet<String>,
}
impl Index{
    pub(super) fn build(scene:&Value,roles:&BTreeMap<String,Referent>,participants:&BTreeSet<String>,worlds:&BTreeSet<String>,complete:bool,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Self,String>{
        let mut out=Self{original:BTreeMap::new(),selected:BTreeMap::new(),exact_alias:BTreeMap::new(),alias_proofs:BTreeMap::new(),conditional_recurring:BTreeMap::new(),participants:participants.clone(),handles:BTreeMap::new(),adjacent:BTreeMap::new(),complete,proof_complete:true,worlds:worlds.clone()};let mut bytes=0u64;
        for(id,r)in roles{
            for n in &r.original{out.original.entry(name_key(n)).or_default().insert(id.clone());}
            for(w,names)in &r.selected{for n in names{out.selected.entry((w.clone(),name_key(n))).or_default().insert(id.clone());}}
        }
        // An opaque occurrence's stable handle is not an object number or
        // a rounded coordinate. Extend colliding prefixes to preserve
        // exact source reference even across overlapping projections.
        let mut order=scene["occurrences"].as_object().into_iter().flatten().map(|(id,_)|id.as_str()).filter(|id|pin(id)).collect::<Vec<_>>();order.sort_unstable();
        for (i,id) in order.iter().enumerate(){if !roles.contains_key(*id)&&!participants.contains(*id){continue;}
            if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source referential identity".into());}
            let mut n=8usize;for other in [i.checked_sub(1).and_then(|i|order.get(i)),order.get(i+1)].into_iter().flatten(){let shared=id.bytes().zip(other.bytes()).take_while(|(a,b)|a==b).count();n=n.max(shared.saturating_add(1));}
            out.handles.insert((*id).into(),id[..n.min(id.len())].into());
        }
        // Only current, complete, exact same-projection pair witnesses can
        // remove an alternative referent. Similar boxes, a shared class
        // and conditional projection merging do not qualify.
        let p=&scene["actualSourceConditionedHigherOrderReasoning"]["actualNativeOriginalSourceProjectionIndividuation"];
        'aliases:for world in p["actualConditionalSourceProjectionIndividuationWorlds"].as_array().into_iter().flatten(){
            let Some(wid)=world["actualConditionalSceneInterpretationId"].as_str().filter(|w|worlds.contains(*w))else{continue;};
            for row in world["actualOriginalSourceLabelIndependentProjectionIndividuation"].as_array().into_iter().flatten().chain(world["actualOriginalSourceSelectedRoleProjectionIndividuations"].as_array().into_iter().flatten()){
                if row["actualConflictingExactProjectionAndDistinctnessEvidence"]!=false{continue;}
                let groups=row["actualExactSameProjectionEquivalenceComponents"].as_array().map(Vec::as_slice).unwrap_or(&[]);
                for witness in row["actualOriginalProjectionRelationshipWitnesses"].as_array().into_iter().flatten().chain(row["actualOriginalSourceProjectionRelationshipWitnesses"].as_array().into_iter().flatten()){
                    if witness["actualSourceProjectionPairIndividuationKind"]!="ExactSameProjection"||witness["actualSourceProjectionPairWitness"]["actualObservedProjectionAliasConflict"]!=false||witness["actualSourceProjectionPairWitness"]["actualExactProjectionAliasWitnesses"].as_array().is_none_or(Vec::is_empty){continue;}
                    let (Some(a),Some(b))=(witness["actualOriginalProjectedRoleOccurrencePair"][0].as_str(),witness["actualOriginalProjectedRoleOccurrencePair"][1].as_str())else{continue;};
                    if !roles.contains_key(a)&&!roles.contains_key(b){continue;}if *work==0{out.proof_complete=false;break 'aliases;}*work-=1;let(x,y)=(&scene["occurrences"][a],&scene["occurrences"][b]);
                    if a==b||!valid(x)||!valid(y)||x["scope"]!=y["scope"]||x["scope"]!=row["actualOriginalSourceCoordinateScope"]||coord(x).is_none()||coord(x)!=coord(y)||!groups.iter().any(|g|g.as_array().is_some_and(|ids|ids.iter().any(|v|v==a)&&ids.iter().any(|v|v==b))){continue;}
                    let Some(proof)=witness["actualOriginalSourceFactReferences"].as_array().filter(|x|!x.is_empty())else{continue;};
                    if !refs(x).iter().chain(refs(y).iter()).all(|f|proof.contains(f)){continue;}
                    let receipt=json!({"actualOriginalProjectionAliasPair":[a,b],"actualConditionalSceneInterpretationId":wid,"actualExactProjectionAliasWitnessDigest":digest(witness),"actualOriginalSourceFactReferences":proof,"actualProjectionAliasNotPhysicalIdentity":true});
                    let cost=crate::cognition::engineering::resident_bytes(&receipt)?.saturating_mul(2).saturating_add(256);
                    if bytes.saturating_add(cost)>memory/4{out.proof_complete=false;continue;}bytes+=cost;
                    out.exact_alias.entry(key_pair(a,b)).or_default().insert(wid.into());out.alias_proofs.insert((key_pair(a,b),wid.into()),receipt);
                }
            }
        }
        // Same recording roles (separate source sample observations) can
        // be conditionally co-referential when connected by exact current
        // original recurrence, never by cross-document name similarity.
        let tr=&scene["actualSourceConditionedHigherOrderReasoning"]["actualNativeOriginalSourceMultiviewStateTrajectory"];
        'roles:for world in tr["actualConditionalMultiviewSourceStateTrajectoryWorlds"].as_array().into_iter().flatten(){
            let Some(wid)=world["actualConditionalSceneInterpretationId"].as_str().filter(|w|worlds.contains(*w))else{continue;};
            for comp in world["actualConditionalSourceRoleTrajectoryComponents"].as_array().into_iter().flatten(){
                if comp["actualCompetingSameDepictionRoleReferences"]!=false||!comp["actualCorrespondingOriginalDepictionSlots"].as_array().into_iter().flatten().flat_map(|x|x["actualOriginalSourceOccurrenceIds"].as_array().into_iter().flatten()).filter_map(Value::as_str).any(|id|roles.contains_key(id)){continue;}let mut graph=BTreeMap::<String,Vec<String>>::new();
                for id in comp["actualAllConditionalSourceRoleRecurrenceWitnessIds"].as_array().into_iter().flatten().filter_map(Value::as_str){
                    if *work==0{out.proof_complete=false;break 'roles;}*work-=1;let r=&scene["relations"][id];
                    let(Some(a),Some(b))=(r["from"].as_str(),r["to"].as_str())else{continue;};let(x,y)=(&scene["occurrences"][a],&scene["occurrences"][b]);
                    if r["relation"]!="roleRecurrence"||r["sourceFacts"].as_array().is_none_or(Vec::is_empty)||x["sourceRoot"]!=y["sourceRoot"]||
                        !r["sourceRelation"].as_str().is_some_and(|k|matches!(k,"source-conditional-native-adjacent-original-track-role-recurrence"|"source-conditional-native-held-shared-sample-role-correspondence"|"source-conditional-native-held-invariant-cross-epoch-role-recurrence"|"source-conditional-native-direct-highres-structure-role-reobservation")){continue;}
                    let(Some(u),Some(v))=(recording_marker(x),recording_marker(y))else{continue;};if u["actualOriginalSourceFactId"]!=v["actualOriginalSourceFactId"]{continue;}
                    graph.entry(a.into()).or_default().push(b.into());graph.entry(b.into()).or_default().push(a.into());
                }
                let mut seen=BTreeSet::new();for id in graph.keys(){if !seen.insert(id.clone()){continue;}let mut members=BTreeSet::from([id.clone()]);let mut q=VecDeque::from([id.clone()]);
                    while let Some(at)=q.pop_front(){for p in graph.get(&at).into_iter().flatten(){if *work==0{out.proof_complete=false;break 'roles;}*work-=1;if seen.insert(p.clone()){members.insert(p.clone());q.push_back(p.clone());}}}
                    let group=digest(&json!([wid,&members]));for id in members{if roles.contains_key(&id){out.conditional_recurring.insert((wid.into(),id),group.clone());}}
                }
            }
        }
        // Relational context descriptors are built from already admitted
        // source relations. Omitted candidates remain unresolved.
        for(id,r)in scene["relations"].as_object().into_iter().flatten(){
            let(Some(a),Some(b))=(r["from"].as_str(),r["to"].as_str())else{continue;};if !participants.contains(a)&&!participants.contains(b){continue;}if *work==0{out.proof_complete=false;break;}*work-=1;
            if r["sourceFacts"].as_array().is_none_or(Vec::is_empty)||!r["status"].as_str().is_some_and(|v|matches!(v,"measured"|"attributed"|"derived")){continue;}
            for k in [a,b]{if !participants.contains(k){continue;}let cost=96u64.saturating_add(id.len()as u64+k.len()as u64);if bytes.saturating_add(cost)>memory/2{out.proof_complete=false;continue;}bytes+=cost;out.adjacent.entry(k.into()).or_default().push(id.clone());}
        }
        Ok(out)
    }
    pub(super) fn handle(&self,scene:&Value,id:&str)->String{self.handles.get(id).cloned().unwrap_or_else(||source_handle(scene,id))}
    fn candidates(&self,name:&str,worlds:&BTreeSet<String>)->BTreeSet<String>{
        let key=name_key(name);let mut out=self.original.get(&key).cloned().unwrap_or_default();
        for w in selected_worlds(&self.worlds,worlds){out.extend(self.selected.get(&(w.clone(),key.clone())).into_iter().flatten().cloned());}out
    }
    fn alias(&self,scene:&Value,a:&str,b:&str,worlds:&BTreeSet<String>)->bool{
        if a==b{return true;}let(x,y)=(&scene["occurrences"][a],&scene["occurrences"][b]);
        if !valid(x)||!valid(y)||x["scope"]!=y["scope"]{return false;}
        let active=selected_worlds(&self.worlds,worlds);!active.is_empty()&&self.exact_alias.get(&key_pair(a,b)).is_some_and(|p|active.is_subset(p))
    }
    fn recurring(&self,a:&str,b:&str,worlds:&BTreeSet<String>)->bool{
        let active=selected_worlds(&self.worlds,worlds);!active.is_empty()&&active.iter().all(|w|self.conditional_recurring.get(&(w.clone(),a.into())).zip(self.conditional_recurring.get(&(w.clone(),b.into()))).is_some_and(|(x,y)|x==y))
    }
    pub(super) fn ambiguity(&self,scene:&Value,id:&str,name:&str,worlds:&BTreeSet<String>)->u8{
        let scope=&scene["occurrences"][id]["scope"];let peers=self.candidates(name,worlds).into_iter().filter(|p|p!=id&&(scene["occurrences"][p]["scope"]==*scope||self.participants.contains(p))).collect::<Vec<_>>();
        if !self.complete||!complete_scope(scene,&scene["occurrences"][id]){return 2;}
        let mut conditional=false;
        for p in peers{if self.alias(scene,id,&p,worlds){continue;}if self.recurring(id,&p,worlds){conditional=true;}else{return 2;}}
        u8::from(conditional)
    }
    fn peers(&self,scene:&Value,id:&str,name:Option<&str>,worlds:&BTreeSet<String>)->Vec<String>{
        let mut ids=if let Some(name)=name{self.candidates(name,worlds)}else{self.participants.clone()};
        ids.remove(id);ids.into_iter().filter(|x|valid(&scene["occurrences"][x])&&!self.alias(scene,id,x,worlds)).collect()
    }
    fn position(&self,scene:&Value,id:&str,peers:&[String])->Option<(String,Value)>{
        if peers.is_empty(){return None;}let a=coord(&scene["occurrences"][id])?;
        let mut coords=Vec::new();for p in peers{coords.push((p.clone(),coord(&scene["occurrences"][p])?));}
        let mut exact=coords.clone();exact.push((id.into(),a));
        // A strict projection order along one axis is a complete
        // distinguishing observation in that actual same-source inventory.
        let mut qualifier=None;
        for (axis,direction)in [(0usize,"left"),(1usize,"top")]{
            exact.sort_by(|x,y|x.1[axis].total_cmp(&y.1[axis]));
            if exact.windows(2).all(|x|x[0].1[axis+2]<=x[1].1[axis]){
                let i=exact.iter().position(|x|x.0==id)?;
                qualifier=Some(if i==0{format!("{direction}most")}else if i+1==exact.len(){if axis==0{"rightmost".into()}else{"bottommost".into()}}else{format!("number {} from the {direction}",i+1)});break;
            }
        }
        if qualifier.is_none(){
            // Orthogonal actual relation conjunction can individuate a
            // source role when neither axis alone distinguishes it.
            let covers=|d:usize,b:[f64;4]|match d{0=>a[2]<=b[0],1=>b[2]<=a[0],2=>a[3]<=b[1],_=>b[3]<=a[1]};
            for x in [0usize,1,2,3]{for y in [None,Some(0usize),Some(1),Some(2),Some(3)]{
                if y.is_some_and(|y|y/2==x/2)||coords.iter().any(|(_,b)|covers(x^1,*b)||y.is_some_and(|y|covers(y^1,*b))){continue;}
                if coords.iter().all(|(_,b)|covers(x,*b)||y.is_some_and(|y|covers(y,*b))){
                    let names=["left","right","upper","lower"];
                    qualifier=Some(if let Some(y)=y{if x<2{format!("{}-{}",names[y],names[x])}else{format!("{}-{}",names[x],names[y])}}else{if x<2{format!("{}-hand",names[x])}else{names[x].to_owned()}});break;
                }
            }if qualifier.is_some(){break;}}
        }
        let q=qualifier?;let mut proof=refs(&scene["occurrences"][id]);for p in peers{proof=combined_refs(proof,refs(&scene["occurrences"][p]));}
        Some((q.clone(),json!({"actualReferenceQualifier":q,"actualOriginalQualifierOccurrenceId":id,"actualOriginalComparedProjectionOccurrenceIds":peers,"actualExactSourceBounds":a,"actualExactComparedSourceBounds":coords,"actualOriginalSourceFactReferences":proof,"actualDistinguishingProjectedOrderAmongExaminedPeers":true,"physicalObjectIdentityEstablished":false})))
    }
    fn context(&self,scene:&Value,id:&str,worlds:&BTreeSet<String>,roles:&BTreeMap<String,Referent>)->Option<(String,Value)>{
        let o=&scene["occurrences"][id];for rid in self.adjacent.get(id).into_iter().flatten(){
            let r=&scene["relations"][rid];let a=r["from"].as_str()?;let b=r["to"].as_str()?;let(other,out)=if a==id{(b,true)}else if b==id{(a,false)}else{continue;};let other_occ=&scene["occurrences"][other];
            if !valid(other_occ)||other_occ["scope"]!=o["scope"]||self.alias(scene,id,other,worlds){continue;}
            let phrase=match(r["relation"].as_str()?,out){
                ("contains",true)=>"containing",("contains",false)=>"inside",
                ("sourcePart",true)=>"with the depicted part",("sourcePart",false)=>"depicted as part of",
                ("sourceConnection",_)=>"connected in the source to",_=>continue};
            let names=roles.get(other).map(|r|{
                if r.original.len()==1{return r.original.clone();}
                selected_worlds(&self.worlds,worlds).iter().filter_map(|w|r.selected.get(w)).flatten().cloned().collect::<BTreeSet<_>>()
            }).unwrap_or_else(||other_occ["sourceCues"].as_array().into_iter().flatten().filter(|c|crate::cognition::workspace::visual_context_graph::source_identity_cue_can_name(other_occ,c)&&c["sourceFacts"].as_array().is_some_and(|x|!x.is_empty())&&c["authority"].as_str().is_some_and(|a|!["conditional","candidate","hypothesis","model","prior"].iter().any(|s|a.contains(s)))).filter_map(|c|c["text"].as_str().map(str::to_owned)).collect());
            let name=if names.len()==1{
                let name=names.first()?.clone();
                let anchors=self.candidates(&name,worlds);if self.complete&&anchors.contains(other)&&anchors.iter().all(|a|a==other||self.alias(scene,other,a,worlds)){name}else{format!("{name} (source reference {})",self.handle(scene,other))}
            }else{format!("source reference {}",self.handle(scene,other))};
            let text=format!("{phrase} {name}");let proof=combined_refs(combined_refs(refs(o),refs(other_occ)),refs(r));
            return Some((text.clone(),json!({"actualReferenceQualifier":text,"actualOriginalQualifierOccurrenceId":id,"actualOriginalContextAnchorOccurrenceId":other,"actualOriginalSourceContextRelationId":rid,"actualOriginalObservedContextRelationKind":r["relation"],"actualOriginalSourceFactReferences":proof,"actualContextAttachmentNotProofOtherRolesLackIt":true,"physicalObjectIdentityEstablished":false})));
        }None
    }
    fn scope_description(&self,o:&Value)->Option<String>{
        if let Some(m)=recording_marker(o){return m["actualOriginalSourceOrdinal"].as_u64().map(|v|format!("at original sample {v}"));}
        if let Some(p)=current_projection_pin(o){return Some(format!("in source depiction {}",&p[..8]));}
        if o["scope"]["kind"]=="artifact"{let spans=o["sourceFacts"].as_array().into_iter().flatten().filter_map(|r|Some((r["sourceByteSpan"][0].as_u64()?,r["sourceByteSpan"][1].as_u64()?))).collect::<BTreeSet<_>>();
            if spans.len()==1{let(a,b)=spans.first()?;return Some(format!("in original text span {a}–{b}"));}}
        if let(Some(a),Some(b),Some(units))=(o["sourceInterval"]["start"].as_i64(),o["sourceInterval"]["end"].as_i64(),o["scope"]["units"].as_str()){return Some(format!("at source interval {a}–{b} {units}"));}
        None
    }
    pub(super) fn describe(&self,scene:&Value,id:&str,base:&str,name:Option<&str>,worlds:&BTreeSet<String>,roles:&BTreeMap<String,Referent>,raw:bool)->(String,Value){
        let o=&scene["occurrences"][id];let handle=self.handle(scene,id);let peers=self.peers(scene,id,name,worlds);let same_scope=peers.iter().filter(|p|scene["occurrences"][p]["scope"]==o["scope"]).cloned().collect::<Vec<_>>();
        let mut text=if raw{format!("source observation {handle}")}else{base.to_owned()};let mut qualifiers=vec![];let mut unique=false;
        if !same_scope.is_empty()&&!raw&&name.is_some(){
            if let Some((q,witness))=self.position(scene,id,&same_scope){text=format!("{text}, {q} among the similarly named projections");qualifiers.push(witness);unique=true;}
            else if let Some((q,witness))=self.context(scene,id,worlds,roles){text=format!("{text}, {q}");qualifiers.push(witness);}
        }
        if peers.iter().any(|p|scene["occurrences"][p]["scope"]!=o["scope"]){if let Some(q)=self.scope_description(o){text=format!("{text}, {q}");qualifiers.push(json!({"actualReferenceQualifier":q,"actualOriginalSourceCoordinateScope":o["scope"],"actualOriginalSourceFactReferences":o["sourceFacts"],"actualSourceDepictionNotPhysicalIdentity":true}));}}
        let complete=self.complete&&complete_scope(scene,o);
        // Keep a stable handle whenever an identically rendered label
        // could denote another source occurrence. It is not a physical
        // object number. A witnessed projected qualifier remains useful
        // even while its exhaustive uniqueness is unestablished.
        if !raw&&(!peers.is_empty()||!complete||name.is_none())&&!text.contains(&handle){text=format!("{text} (source reference {handle})");}
        let mut alias_witnesses=vec![];
        if let Some(name)=name{for other in self.candidates(name,worlds){if other==id||!self.alias(scene,id,&other,worlds){continue;}let key=key_pair(id,&other);for w in selected_worlds(&self.worlds,worlds){if let Some(v)=self.alias_proofs.get(&(key.clone(),w.clone())){alias_witnesses.push(v.clone());}}}}
        let mut proof=qualifiers.iter().chain(&alias_witnesses).fold(refs(o),|a,v|combined_refs(a,v["actualOriginalSourceFactReferences"].as_array().into_iter().flatten().cloned()));
        for p in &peers{proof=combined_refs(proof,refs(&scene["occurrences"][p]));}
        (text.clone(),json!({"actualOriginalSourceOccurrenceId":id,"actualStableSourceOccurrenceReference":handle,"actualSourceReferentExpression":text,"actualOriginalCoordinateScope":o["scope"],"actualOtherPotentialSourceReferenceOccurrences":peers,
          "actualOriginalSourceReferenceQualifiers":qualifiers,"actualOriginalExactProjectionAliasWitnesses":alias_witnesses,"actualOriginalSourceFactReferences":proof,"actualReferenceCandidateInventoryCompleteWithinGrant":complete,"actualReferenceRelationAndAliasProofInventoryCompleteWithinGrant":self.proof_complete,
          "actualUniqueProjectedQualifierAmongExaminedSameScopePeers":unique&&complete,
          "actualOccurrenceHandleNotObjectNumberOrPhysicalIdentity":true,"actualOtherUnresolvedReferentsNotNegativeObservation":true}))
    }
}
