//! Proof-carrying role identity for ordinary source query joins. Keep
//! actual original atoms and projections intact. Canonical join keys are
//! permitted only within one current independently supported source world.
use super::*;

#[derive(Clone)]
struct Entry{canonical:String,members:BTreeSet<String>,witness:Value,cross_scope:bool}
#[derive(Default)]
pub(super) struct Catalog{worlds:BTreeMap<String,BTreeMap<String,Entry>>,deferred:usize,exact_groups:usize,cross_groups:usize}

fn pair(a:&str,b:&str)->(String,String){if a<=b{(a.into(),b.into())}else{(b.into(),a.into())}}
fn live_occurrence(scene:&Value,id:&str,filter:Option<&BTreeSet<String>>)->bool{
 filter.is_none_or(|f|f.contains(id))&&checked(&scene["occurrences"][id])
}
/// Reopen the current exact source fact/span identities rather than
/// accepting a digest-shaped string produced by an unrelated observer.
struct ProofAuthority<'a>{
 facts:BTreeMap<(&'a str,&'a str),&'a Fact>,
 docs:Vec<(&'a str,&'a str,String,&'a str)>,
 checked:BTreeMap<String,bool>
}
impl<'a> ProofAuthority<'a>{
 fn new(s:&'a Interaction)->Result<Self,String>{
    let mut facts=BTreeMap::new();for(root,fs)in s.evidence.original_visual_facts(){for f in fs{if !f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root{facts.insert((root,f.id.as_str()),f);}}}
    Ok(Self{facts,docs:s.evidence.selected_document_witnesses()?,checked:BTreeMap::new()})
 }
 fn valid(&mut self,refs:&Value)->bool{
    let Some(rows)=refs.as_array().filter(|v|!v.is_empty())else{return false;};
    rows.iter().all(|r|{
        let key=hash(r);if let Some(v)=self.checked.get(&key){return *v;}
        let accepted=if let Some(root)=r["sourceRoot"].as_str(){
            if let(Some(id),Some(d))=(r["sourceFactId"].as_str(),r["sourceFactDigest"].as_str()){
                self.facts.get(&(root,id)).is_some_and(|f|asterion_store::persistence::hash(&serde_json::to_vec(f).unwrap_or_default())==d)
            }else if let(Some(pin),Some(scope),Some(a),Some(b),Some(d))=(r["sourceArtifactSha256"].as_str(),r["sourceSelectedScopeDigest"].as_str(),r["sourceByteSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok()),r["sourceByteSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok()),r["sourceByteSpanDigest"].as_str()){
                a<b&&self.docs.iter().any(|(x,p,k,t)|*x==root&&*p==pin&&k==scope&&t.get(a..b).is_some_and(|text|asterion_store::persistence::hash(text.as_bytes())==d))
            }else{false}
        }else{false};
        self.checked.insert(key,accepted);accepted
    })
 }
}
fn members(scene:&Value,v:&Value,filter:Option<&BTreeSet<String>>)->Option<(String,String)>{
 let (a,b)=(v[0].as_str()?,v[1].as_str()?);
 (a!=b&&live_occurrence(scene,a,filter)&&live_occurrence(scene,b,filter)).then(||pair(a,b))
}
fn insert_edge(edges:&mut BTreeMap<(String,String),Vec<Value>>,k:(String,String),proof:Value){
 let row=edges.entry(k).or_default();if !row.contains(&proof){row.push(proof);}
}
/// A complete-link group is required rather than transitive closure over
/// isolated pair agreements. A chain A=B, B=C is not allowed to erase
/// unresolved counterevidence about A versus C.
fn complete_groups(edges:&BTreeMap<(String,String),Vec<Value>>,excluded:&BTreeSet<String>,work:&mut u64,c:&AtomicBool)->Result<(Vec<BTreeSet<String>>,usize),String>{
 let mut graph=BTreeMap::<String,BTreeSet<String>>::new();for(a,b)in edges.keys(){graph.entry(a.clone()).or_default().insert(b.clone());graph.entry(b.clone()).or_default().insert(a.clone());}
 let mut visited=BTreeSet::<String>::new();let mut result=vec![];let mut pending=0usize;
 for root in graph.keys(){if visited.contains(root){continue;}let mut stack=vec![root.clone()];let mut component=BTreeSet::new();
    while let Some(id)=stack.pop(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: exact original source role identity join".into());}if !visited.insert(id.clone()){continue;}component.insert(id.clone());stack.extend(graph.get(&id).into_iter().flatten().filter(|x|!visited.contains(*x)).cloned());}
    if component.len()<2||!component.is_disjoint(excluded){continue;}
    let mut complete=true;for(i,a)in component.iter().enumerate(){for b in component.iter().skip(i+1){
        if *work==0{pending+=1;complete=false;break;}*work-=1;if !edges.contains_key(&pair(a,b)){complete=false;}
    }}
    if complete{result.push(component);}
 }Ok((result,pending))
}
fn components_proof(group:&BTreeSet<String>,edges:&BTreeMap<(String,String),Vec<Value>>)->Vec<Value>{
 let mut proof=vec![];for(i,a)in group.iter().enumerate(){for b in group.iter().skip(i+1){proof.extend(edges.get(&pair(a,b)).into_iter().flatten().cloned());}}proof
}
fn add_unresolved_projection_members(row:&Value,excluded:&mut BTreeSet<String>){
 for p in row["actualUnresolvedOrConflictingProjectionComponents"].as_array().into_iter().flatten(){excluded.extend(p["actualOriginalSourceProjectionComponent"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 if row["actualConflictingExactProjectionAndDistinctnessEvidence"]==true{
    for group in row["actualExactSameProjectionEquivalenceComponents"].as_array().into_iter().flatten(){excluded.extend(group.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 }
}
fn valid_exact_pair(scene:&Value,row:&Value,scope:&Value,filter:Option<&BTreeSet<String>>,authority:&mut ProofAuthority<'_>)->Option<(String,String)>{
 let(a,b)=members(scene,&row["actualOriginalProjectedRoleOccurrencePair"],filter)?;
 if &scene["occurrences"][&a]["scope"]!=scope||&scene["occurrences"][&b]["scope"]!=scope||scene["occurrences"][&a]["normalizedBounds"]!=scene["occurrences"][&b]["normalizedBounds"]||scene["occurrences"][&a]["normalizedBounds"].is_null(){return None;}
 let w=&row["actualSourceProjectionPairWitness"];
 (row["actualSourceProjectionPairIndividuationKind"]=="ExactSameProjection"&&w["actualObservedProjectionAliasConflict"]==false&&w["actualExactProjectionAliasWitnesses"].as_array().is_some_and(|a|!a.is_empty())&&w["actualDistinctProjectionWitnesses"].as_array().is_some_and(Vec::is_empty)&&authority.valid(&row["actualOriginalSourceFactReferences"])).then_some((a,b))
}
pub(super) fn acquire(s:&Interaction,scene:&Value,filter:Option<&BTreeSet<String>>,cross_scope:bool,grant:&Value,c:&AtomicBool)->Result<Catalog,String>{
 let mut cat=Catalog::default();let mut work=grant["work"].as_u64().unwrap_or(10000)/6;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;let mut resident=0u64;
 let current=scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten().filter_map(|w|w["conditionalSceneInterpretationId"].as_str().map(|id|(id.to_owned(),w))).collect::<BTreeMap<_,_>>();
 for id in current.keys(){cat.worlds.entry(id.clone()).or_default();}
 let projection=&scene["actualSourceConditionedHigherOrderReasoning"]["actualNativeOriginalSourceProjectionIndividuation"];
 if projection["schema"]!="asterion.control.native-source-projection-individuation/1"{return Ok(cat);}
 let mut authority=ProofAuthority::new(s)?;
 for row in projection["actualConditionalSourceProjectionIndividuationWorlds"].as_array().into_iter().flatten(){
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source role identity acquisition".into());}
    let Some(wid)=row["actualConditionalSceneInterpretationId"].as_str().filter(|x|current.contains_key(*x)||current.is_empty()&&*x=="measured-source-only")else{continue;};
    let mut edge=BTreeMap::<(String,String),Vec<Value>>::new();let mut excluded=BTreeSet::<String>::new();
    for r in row["actualOriginalSourceLabelIndependentProjectionIndividuation"].as_array().into_iter().flatten().chain(row["actualOriginalSourceSelectedRoleProjectionIndividuations"].as_array().into_iter().flatten()){
        add_unresolved_projection_members(r,&mut excluded);
        let scope=&r["actualOriginalSourceCoordinateScope"];
        for p in r["actualOriginalProjectionRelationshipWitnesses"].as_array().into_iter().flatten(){
            if work==0{cat.deferred+=1;break;}work-=1;
            if p["actualSourceProjectionPairWitness"]["actualObservedProjectionAliasConflict"]==true{if let Some((a,b))=members(scene,&p["actualOriginalProjectedRoleOccurrencePair"],filter){excluded.extend([a,b]);}continue;}
            if let Some(key)=valid_exact_pair(scene,p,scope,filter,&mut authority){insert_edge(&mut edge,key,p.clone());}
        }
    }
    let(groups,pending)=complete_groups(&edge,&excluded,&mut work,c)?;cat.deferred+=pending;
    let domain=cat.worlds.entry(wid.into()).or_default();
    for group in groups{
        let canonical=group.first().unwrap().clone();let evidence=components_proof(&group,&edge);let witness=json!({"actualOriginalSourceRoleJoinKind":"exact-same-source-projection","actualSourceOccurrenceIds":group,"actualCanonicalSourceJoinOccurrence":canonical,"actualCurrentSourceJoinWorld":wid,"actualCompletePairwiseOriginalSourceProjectionJoinWitnesses":evidence,"actualExactSameProjectionNotPhysicalObjectIdentity":true});
        let cost=crate::cognition::engineering::resident_bytes(&witness)?.saturating_mul(2).saturating_mul(group.len()as u64);
        if resident.saturating_add(cost)>memory{cat.deferred+=1;continue;}resident+=cost;cat.exact_groups+=1;
        for id in &group{domain.insert(id.clone(),Entry{canonical:canonical.clone(),members:group.clone(),witness:witness.clone(),cross_scope:false});}
    }
    if !cross_scope{continue;}
    // Contextual cross-source role recurrence uses a second, distinct
    // equivalence key. Never use it to identify same physical objects,
    // combine coordinate measures or count projections.
    let mut cross=BTreeMap::<(String,String),Vec<Value>>::new();
    for r in row["actualOriginalCrossSourceRoleJoinPairs"].as_array().into_iter().flatten(){
        if work==0{cat.deferred+=1;break;}work-=1;
        let Some((a,b))=members(scene,&r["actualOriginalSourceRoleCorrespondenceJoinPair"],filter)else{continue;};let Some(rid)=r["actualOriginalSourceRoleCorrespondenceRelationId"].as_str()else{continue;};let rel=&scene["relations"][rid];
        if r["actualExactCurrentIdentifierAndContextRevalidated"]!=true||r["actualOriginalRoleCorrespondenceNotSameProjectionOrPhysicalObject"]!=true||!authority.valid(&r["actualOriginalSourceFactReferences"])||rel["relation"]!="roleRecurrence"||rel["status"]!="conditional"||rel["sourceRelation"]!="source-conditional-cross-media-hierarchical-role-reference"||!current.get(wid).is_some_and(|w|w["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten().any(|a|a["actualSourceRelationId"]==rid&&a["conditionalSharedSourceRecurrenceSelected"]==true)){continue;}
        if !rel["from"].as_str().zip(rel["to"].as_str()).is_some_and(|(x,y)|pair(x,y)==(a.clone(),b.clone()))||scene["occurrences"][&a]["scope"]==scene["occurrences"][&b]["scope"]{continue;}
        let x=domain.get(&a).map(|p|p.canonical.as_str()).unwrap_or(&a);let y=domain.get(&b).map(|p|p.canonical.as_str()).unwrap_or(&b);if x==y{continue;}insert_edge(&mut cross,pair(x,y),r.clone());
    }
    let(groups,pending)=complete_groups(&cross,&BTreeSet::new(),&mut work,c)?;cat.deferred+=pending;
    for group in groups{
        // A single role correspondence per scope, no two distinct
        // projected entities in one scope merged via another source.
        let scopes=group.iter().map(|id|hash(&scene["occurrences"][id]["scope"])).collect::<BTreeSet<_>>();if scopes.len()!=group.len(){continue;}
        let canonical=group.first().unwrap().clone();let mut all=BTreeSet::new();let mut exact=vec![];
        for id in &group{if let Some(p)=domain.get(id){all.extend(p.members.clone());if !exact.contains(&p.witness){exact.push(p.witness.clone());}}else{all.insert(id.clone());}}
        let witness=json!({"actualOriginalSourceRoleJoinKind":"conditional-cross-source-role-correspondence","actualSourceOccurrenceIds":all,"actualCanonicalSourceJoinOccurrence":canonical,"actualCurrentSourceJoinWorld":wid,"actualExactSameProjectionSubgroupWitnesses":exact,"actualCompletePairwiseOriginalCrossSourceRoleCorrespondenceWitnesses":components_proof(&group,&cross),"actualCrossSourceRoleJoinNotProjectionEqualityOrSharedCoordinateScope":true,"physicalObjectIdentityEstablished":false});
        let cost=crate::cognition::engineering::resident_bytes(&witness)?.saturating_mul(2).saturating_mul(all.len()as u64);if resident.saturating_add(cost)>memory{cat.deferred+=1;continue;}resident+=cost;cat.cross_groups+=1;
        for id in &all{domain.insert(id.clone(),Entry{canonical:canonical.clone(),members:all.clone(),witness:witness.clone(),cross_scope:true});}
    }
 }
 Ok(cat)
}
pub(super) fn aliases(cat:&mut Catalog,refs:&mut BTreeMap<String,Vec<(String,Value)>>,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let participants=cat.worlds.values().flat_map(|m|m.keys()).collect::<BTreeSet<_>>();let before=refs.iter().filter(|(id,_)|participants.contains(id)).map(|(id,v)|(id.clone(),v.clone())).collect::<BTreeMap<_,_>>();let mut bytes=0u64;let mut work=grant["work"].as_u64().unwrap_or(10000)/8;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;
 for(wid,map)in &cat.worlds{for(id,entry)in map{for original in entry.members.iter().filter(|r|*r!=id){
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source role alias evidence".into());}
    let exact_id=json!({"actualOriginalSourceOccurrenceId":original,"actualOriginalOccurrenceIdentifierNotLexicalSurface":true});
    for(label,w)in before.get(original).into_iter().flatten().map(|(a,b)|(a.as_str(),b)).chain(std::iter::once((original.as_str(),&exact_id))){
        if work==0{cat.deferred+=1;continue;}work-=1;
        if w["actualCompatibleReferenceInterpretationIds"].as_array().is_some_and(|a|!a.iter().any(|x|x==wid)){continue;}
        let witness=json!({"actualOriginalSourceOccurrenceId":id,"actualOriginalReferenceWitnessFromOtherQualifiedRoleOccurrence":w,"actualCompatibleReferenceInterpretationIds":[wid],"actualCurrentExactSourceIdentityJoinWitness":entry.witness,"actualReferenceTransferNotPhysicalIdentity":true});
        let cost=crate::cognition::engineering::resident_bytes(&witness)?.saturating_mul(2).saturating_add(label.len()as u64);
        if bytes.saturating_add(cost)>memory{cat.deferred+=1;continue;}bytes+=cost;refs.entry(id.clone()).or_default().push((label.to_owned(),witness));
    }
 }}}
 Ok(())
}
fn occurrence_terms(value:&Value,map:&BTreeMap<String,Entry>,ids:&mut BTreeSet<String>){
 let mut stack=vec![value];while let Some(v)=stack.pop(){match v{Value::String(id)if map.contains_key(id)=>{ids.insert(id.clone());},Value::Array(a)=>stack.extend(a),Value::Object(o)=>stack.extend(o.values()),_=>{}}}
}
pub(super) fn bind_candidates(cat:&mut Catalog,rows:&mut [Vec<Candidate>],grant:&Value,c:&AtomicBool)->Result<(),String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/6;let mut bytes=0u64;let mut work=grant["work"].as_u64().unwrap_or(10000)/6;
 for row in rows{
    let existing=std::mem::take(row);
    for p in existing{
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: current source role join alternatives".into());}
        let mut affected=false;for map in cat.worlds.values(){let mut ids=BTreeSet::new();for arg in &p.atom.arguments{occurrence_terms(arg,map,&mut ids);}affected|=!ids.is_empty();}
        if !affected{row.push(p);continue;}
        let mut any=false;
        for(wid,map)in cat.worlds.iter().filter(|(w,_)|p.world.as_ref().is_none_or(|v|v==*w)){
            if work==0{cat.deferred+=1;continue;}work-=1;
            let mut ids=BTreeSet::new();for arg in &p.atom.arguments{occurrence_terms(arg,map,&mut ids);}
            let mut candidate=p.clone();candidate.world=Some(wid.clone());let mut mappings=BTreeMap::<String,String>::new();let mut witnesses=vec![];let mut role_cross=false;
            let mut cross_roles=BTreeMap::<String,usize>::new();for id in &ids{let e=&map[id];if e.cross_scope{*cross_roles.entry(e.canonical.clone()).or_default()+=1;}}
            for id in ids{let e=&map[&id];
                // Original relations may intentionally concern two
                // distinct observed projections of the same role. Do not
                // turn that actual multi-operand source relation into a
                // reflexive or single-projection relation.
                if e.cross_scope&&cross_roles.get(&e.canonical).copied().unwrap_or(0)>1{continue;}
                mappings.insert(id,e.canonical.clone());role_cross|=e.cross_scope;if !witnesses.contains(&e.witness){witnesses.push(e.witness.clone());}
            }
            if !mappings.is_empty(){
                candidate.proof["actualCurrentSourceRoleJoinCanonicalKeys"]=json!(mappings);
                candidate.proof["actualExactCurrentSourceRoleJoinWitnesses"]=json!(witnesses);
                candidate.proof["actualCurrentSourceRoleJoinUsesCrossSourceContext"]=json!(role_cross);
                candidate.proof["actualOriginalSourceAtomRetainedAcrossRoleJoin"]=json!(candidate.atom);
                if role_cross{candidate.proof["actualSourceQualifierBeforeRoleJoin"]=json!(candidate.qualification);candidate.qualification="conditional-source-qualified-role-correspondence-join".into();}
            }
            let cost=crate::cognition::engineering::resident_bytes(&candidate.proof)?.saturating_mul(2).saturating_add(512);
            if bytes.saturating_add(cost)>memory{cat.deferred+=1;continue;}bytes+=cost;row.push(candidate);any=true;
        }
        // A candidate belonging to a world outside the join catalog keeps
        // its original exact identity. A resource-deferred affected world
        // is not silently described as a completed alternative.
        if !any&&p.world.as_ref().is_some_and(|w|!cat.worlds.contains_key(w)){row.push(p);}
    }
 }Ok(())
}
pub(super) fn term(candidate:&Candidate,v:&Value)->Value{
 let m=&candidate.proof["actualCurrentSourceRoleJoinCanonicalKeys"];if m.is_null(){return v.clone();}
 match v{Value::String(s)=>m.get(s.as_str()).cloned().unwrap_or_else(||v.clone()),Value::Array(a)=>json!(a.iter().map(|x|term(candidate,x)).collect::<Vec<_>>()),Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|(k.clone(),term(candidate,x))).collect()),_=>v.clone()}
}
pub(super) fn args(candidate:&Candidate)->Vec<Value>{candidate.atom.arguments.iter().map(|v|term(candidate,v)).collect()}
pub(super) fn summary(c:&Catalog)->Value{json!({"actualCurrentWorldExactSourceProjectionJoinGroups":c.exact_groups,"actualCurrentWorldConditionalCrossSourceRoleJoinGroups":c.cross_groups,"actualResourceDeferredOriginalRoleIdentityJoinWork":c.deferred,"actualOriginalSourceAtomsAndProjectionCoordinatesNotRewritten":true,"actualRoleJoinNotPhysicalObjectOrEventIdentity":true})}
pub(super) fn deferred(c:&Catalog)->usize{c.deferred}
