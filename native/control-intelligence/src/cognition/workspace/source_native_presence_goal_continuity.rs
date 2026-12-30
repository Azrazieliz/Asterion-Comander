//! Elysium and ordinary contextual reasoning share persistent, individually
//! source-bound native goal episodes, not just appraisal scores or proposal
//! hashes. A later source can answer, oppose or refine an earlier actual goal.
//! Retention never extends source access; identity/coordinate scope remains
//! exact, and an unavailable source is not evidence that a claim became false.
use super::*;
use crate::cognition::semantic::{Atom,variable};
const FIELD:&str="nativePresenceSourceGoalContinuity";
const SCHEMA:&str="asterion.control.native-presence-source-goal-continuity/1";
pub(super) type Docs<'a>=Vec<(&'a str,&'a str,String,&'a str)>;

pub(super) fn reference_valid(live:&Live,r:&Value,docs:&Docs)->bool{
    if live.valid_ref(r){return true;}
    if r["authority"]!="selectedArtifactSpan"{return false;}
    let(Some(root),Some(pin),Some(scope),Some(fragment),Some(a),Some(b))=(
        r["sourceRoot"].as_str(),r["sourceArtifactSha256"].as_str(),
        r["sourceSelectedScopeDigest"].as_str(),r["sourceByteSpanDigest"].as_str(),
        r["sourceByteSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok()),
        r["sourceByteSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok()))else{return false;};
    live.reviewed_roots.contains(root)&&docs.iter().any(|(x,p,d,t)|*x==root&&*p==pin&&d.as_str()==scope&&t.get(a..b).is_some_and(|v|exact_hash(v)==fragment))
}
fn occurrence_pin(o:&Value)->String{hash(&json!([o["sourceRoot"],o["sourceNode"],o["scope"],o["sourceFacts"],o["normalizedBounds"],o["sourceInterval"]]))}
fn refs_of(v:&Value,live:&Live,docs:&Docs)->Option<Vec<Value>>{
    let mut result=BTreeMap::<String,Value>::new();let mut queue=vec![v];
    while let Some(x)=queue.pop(){
        if x["sourceRoot"].is_string()&&(x["sourceFactDigest"].is_string()||x["sourceByteSpanDigest"].is_string()){
            if !reference_valid(live,x,docs){return None;}result.insert(hash(x),x.clone());continue;
        }
        if let Some(a)=x.as_array(){queue.extend(a);}
        else if let Some(o)=x.as_object(){queue.extend(o.values());}
    }
    Some(result.into_values().collect())
}
fn anchor(scene:&Value,id:&str,live:&Live,docs:&Docs)->Option<Value>{
    let o=&scene["occurrences"][id];let root=o["sourceRoot"].as_str()?;
    let refs=o["sourceFacts"].as_array()?;
    if refs.is_empty()||!live.reviewed_roots.contains(root)||!refs.iter().all(|r|reference_valid(live,r,docs)){return None;}
    Some(json!({"actualOriginalSourceOccurrenceId":id,"actualSourceOccurrenceDigest":occurrence_pin(o),
        "actualOriginalSourceRoot":root,"actualExactSourceFactReferences":refs}))
}
fn valid_goal(r:&Value,live:&Live,docs:&Docs)->bool{
    let roots=strings(&r["actualOriginalGoalSourceRoots"]);
    if roots.is_empty()||!roots.is_subset(&live.roots)||r["actualOriginalGoalSource"].as_str().is_none_or(|v|!live.roots.contains(v)){return false;}
    let Ok(a)=serde_json::from_value::<Atom>(r["actualOriginalNativeGoalAtom"].clone())else{return false;};
    if a.validate(false).is_err(){return false;}
    let Some(domains)=r["actualOriginalArgumentAnchorDomains"].as_array().filter(|v|v.len()==a.arguments.len())else{return false;};
    let mut has=false;
    for domain in domains{
        for anchor in domain.as_array().into_iter().flatten(){
            if !anchor["actualOriginalSourceOccurrenceId"].is_string()||!anchor["actualSourceOccurrenceDigest"].is_string()||
                anchor["actualExactSourceFactReferences"].as_array().is_none_or(|refs|refs.is_empty()||!refs.iter().all(|r|reference_valid(live,r,docs))){return false;}
            has=true;
        }
    }
    has
}
fn retained(s:&Interaction,live:&Live,docs:&Docs)->Vec<Value>{
    let state=&s.discourse[FIELD];
    if state["schema"]!=SCHEMA||state["digest"]!=hash(&state["records"]){return vec![];}
    let mut result=state["records"].as_array().into_iter().flatten().filter(|r|valid_goal(r,live,docs)).cloned().collect::<Vec<_>>();
    let graph=if result.iter().any(|r|r["actualLastOrdinaryNativeAttributedGoalProof"].is_object()){crate::cognition::workspace::meaning_context::retained(s).ok().flatten()}else{None};
    for r in &mut result{
        if r["actualLastSourceProofFactReferences"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().any(|x|!reference_valid(live,x,docs)))||
            r["actualLastSourceProofRoots"].as_array().is_some_and(|_|!strings(&r["actualLastSourceProofRoots"]).is_subset(&live.roots)){
            r["actualLastSourceGoalDisposition"]=json!("source-goal-unresolved");
            r["actualLastNativeSourceGoalProofDigest"]=Value::Null;
            r["actualLastSourceProofFactReferences"]=Value::Null;
            r["actualLastSourceProofRoots"]=Value::Null;
            r["actualLastSourceGoalScalarAnswerAlternatives"]=Value::Null;r["actualCompetingPriorExactSourceGoalProofDigest"]=Value::Null;r["actualLastSourceGoalProofInventoryComplete"]=Value::Null;r["actualLastSourceGoalReferenceAssessmentComplete"]=Value::Null;
            r["actualPriorSourceProofNoLongerAvailable"]=json!(true);
        }
        if let Some(source)=r["actualLastOrdinaryNativeAttributedGoalSource"].as_str(){
            let proof=&r["actualLastOrdinaryNativeAttributedGoalProof"];
            let valid=live.roots.contains(source)&&if proof.is_object(){r["actualLastOrdinaryNativeAttributedGoalRevision"]==hash(proof)&&proof["actualOriginalOwnerSource"]==source&&serde_json::from_value::<Atom>(r["actualOriginalNativeGoalAtom"].clone()).ok().is_some_and(|goal|graph.as_ref().is_some_and(|g|valid_ephemeral_owner_assertion(s,g,proof,&goal)))}else{s.knowledge.bases.iter().any(|f|f.valid.contains(s.time)&&f.sources.iter().any(|x|x==source)&&r["actualLastOrdinaryNativeAttributedGoalRevision"]==hash(&json!(f)))};
            if !valid{for key in ["actualLastOrdinaryNativeAttributedGoalSource","actualLastOrdinaryNativeAttributedGoalRevision","actualLastOrdinaryNativeAttributedGoalDisposition","actualLastOrdinaryNativeAttributedGoalAtom","actualLastOrdinaryNativeAttributedGoalProof"]{r[key]=Value::Null;}}
        }
    }
    result
}
pub(super) fn roots(s:&Interaction,live:&Live)->BTreeSet<String>{
    if s.discourse[FIELD]["schema"]!=SCHEMA{return BTreeSet::new();}
    let docs=s.evidence.explanatory_document_refs().unwrap_or_default();
    let mut roots=BTreeSet::new();
    for r in retained(s,live,&docs){roots.extend(strings(&r["actualOriginalGoalSourceRoots"]));roots.extend(strings(&r["actualLastSourceProofRoots"]));if let Some(source)=r["actualLastOrdinaryNativeAttributedGoalSource"].as_str(){roots.insert(source.into());}}
    roots
}

#[derive(Clone)]
pub(super) struct Candidate{pub(super) atom:Atom,pub(super) refs:Vec<Value>,pub(super) roots:BTreeSet<String>,pub(super) world:Option<String>,pub(super) qualification:&'static str,pub(super) witness:String,pub(super) contested:bool}
fn add(out:&mut BTreeMap<(String,usize),Vec<Candidate>>,atom:Atom,refs:Vec<Value>,roots:BTreeSet<String>,world:Option<String>,qualification:&'static str,witness:String,contested:bool,wanted:&BTreeSet<(String,usize)>){
    let sig=(atom.predicate.clone(),atom.arguments.len());
    if !wanted.contains(&sig)||refs.is_empty()||roots.is_empty()||atom.validate(true).is_err(){return;}
    let entry=out.entry(sig).or_default();
    if !entry.iter().any(|r|r.atom==atom&&r.world==world&&r.witness==witness){entry.push(Candidate{atom,refs,roots,world,qualification,witness,contested});}
}
type SourceCandidates=BTreeMap<(String,usize),Vec<Candidate>>;
struct PartialInventory{attempted_grant:u64,rows:SourceCandidates,bytes:u64}
pub(super) struct InventoryRead{pub(super) candidates:SourceCandidates,pub(super) complete:bool}
/// Shared immutable, verified current-scene working inventory for one
/// native presence plan. Never serialized, never a new evidence source.
/// Actual terminal source retirement invalidates it even within this plan.
pub(super) struct SharedProofInventory{
 scope:Option<String>,completed:SourceCandidates,partials:BTreeMap<String,PartialInventory>,
 owner_role_rows:Option<BTreeMap<String,Value>>,used:u64,limit:u64,
 scans:u64,complete_bucket_reuses:u64,partial_reuses:u64,
}
impl SharedProofInventory{
 pub(super) fn new(memory:u64)->Self{Self{scope:None,completed:BTreeMap::new(),partials:BTreeMap::new(),owner_role_rows:None,used:0,limit:memory/12,scans:0,complete_bucket_reuses:0,partial_reuses:0}}
 fn invalidate(&mut self){self.scope=None;self.completed.clear();self.partials.clear();self.owner_role_rows=None;self.used=0;}
 pub(super) fn receipt(&self)->Value{json!({"actualCurrentPlanSourceProofInventoryScans":self.scans,"actualCompletedSourceSignatureBucketsReused":self.complete_bucket_reuses,"actualResourceIncompleteSourceInventoryWorkingSetsReused":self.partial_reuses,"actualCurrentPlanTransientProofInventoryBytes":self.used,"actualNoDurableEvidenceOrExternalAuthorityCreated":true})}
}
fn candidate_extent(rows:&SourceCandidates)->Result<u64,String>{let mut memory=0u64;for row in rows.values().flatten(){let bytes=crate::cognition::engineering::resident_bytes(&json!([row.atom,row.refs,row.roots,row.world,row.qualification,row.witness,row.contested]))?.saturating_mul(2);memory=memory.saturating_add(bytes);}Ok(memory)}
fn merge_candidates(out:&mut SourceCandidates,other:&SourceCandidates){for(sig,rows)in other{let entry=out.entry(sig.clone()).or_default();for p in rows{if !entry.iter().any(|r|r.atom==p.atom&&r.world==p.world&&r.witness==p.witness){entry.push(p.clone());}}}}
/// Complete signature buckets are reusable without re-examining original
/// facts. An incomplete exact signature working set never proves absence;
/// a genuinely larger grant can extend it, while a repeated no-larger
/// grant on the identical immutable scene retains the same partial proof
/// without repeating its failed search or spending synthetic work.
pub(super) fn inventory(s:&Interaction,scene:&Value,live:&Live,docs:&Docs,wanted:&BTreeSet<(String,usize)>,cache:&mut SharedProofInventory,work:&mut u64,c:&AtomicBool)->Result<InventoryRead,String>{
 stop(c)?;
 if wanted.is_empty(){return Ok(InventoryRead{candidates:BTreeMap::new(),complete:true});}
 if scene["schema"]!="asterion.control.native-unified-perceptual-scene/1"||scene["candidateProjectionOnly"]==true||!s.evidence.source_packet_generation_current(){cache.invalidate();return Ok(InventoryRead{candidates:BTreeMap::new(),complete:false});}
 let scope=hash(&json!([s as *const Interaction as usize,scene as *const Value as usize,s.source,s.time,s.evidence.source_packet_lease(),s.evidence.source_packet_generation(),s.knowledge.revision,live.roots]));
 if cache.scope.as_deref()!=Some(scope.as_str()){cache.invalidate();cache.scope=Some(scope);}
 let mut result=SourceCandidates::new();let mut missing=BTreeSet::new();
 for sig in wanted{if let Some(rows)=cache.completed.get(sig){cache.complete_bucket_reuses+=1;result.insert(sig.clone(),rows.clone());}else{missing.insert(sig.clone());}}
 if missing.is_empty(){return Ok(InventoryRead{candidates:result,complete:true});}
 let key=hash(&json!(missing));let previous=cache.partials.get(&key);
 if let Some(old)=previous.filter(|p|p.attempted_grant>=*work){cache.partial_reuses+=1;merge_candidates(&mut result,&old.rows);return Ok(InventoryRead{candidates:result,complete:false});}
 if *work==0{return Ok(InventoryRead{candidates:result,complete:false});}
 // The active exact owner-attributed role receipt index is immutable
 // within this source plan, not rebuilt for each desired class signature.
 let requested_grant=*work;
 let need_roles=(missing.contains(&("instance_of".into(),2))||missing.contains(&("type".into(),2)))&&scene["occurrences"].as_object().into_iter().flatten().any(|(_,o)|o["sourceAttributes"].as_array().into_iter().flatten().any(|a|a["actualOwnerAttributedSourceRoleCorrection"].is_object()));let mut local_roles=None;let mut owner_role_deferred=false;
 if need_roles&&cache.owner_role_rows.is_none(){
  if *work<8{owner_role_deferred=true;}else{
   let rows=crate::cognition::workspace::visual_context_graph::live_goal_role_revision_rows(s).into_iter().filter_map(|v|v["actualOriginalOwnerRoleRevision"]["actualSourceRoleCorrectionId"].as_str().map(str::to_owned).map(|id|(id,v))).collect::<BTreeMap<_,_>>();
   *work=work.saturating_sub((rows.len()as u64).saturating_add(1));
   let bytes=crate::cognition::engineering::resident_bytes(&json!(rows))?.saturating_mul(2);
   if cache.used.saturating_add(bytes)<=cache.limit{cache.used+=bytes;cache.owner_role_rows=Some(rows);}else{local_roles=Some(rows);}
  }
 }
 cache.scans+=1;
 let mut rows=scan_inventory(scene,live,docs,&missing,cache.owner_role_rows.as_ref().or(local_roles.as_ref()),work,c)?;
 if !s.evidence.source_packet_generation_current(){cache.invalidate();return Ok(InventoryRead{candidates:BTreeMap::new(),complete:false});}
 let complete=*work>0&&!owner_role_deferred;let previous=cache.partials.remove(&key);if let Some(old)=previous{cache.used=cache.used.saturating_sub(old.bytes);if !complete{merge_candidates(&mut rows,&old.rows);}}
 merge_candidates(&mut result,&rows);
 if complete{
  // Empty buckets are also complete original-source searches; they are
  // not generalized negative world facts.
  let completed=missing.iter().map(|sig|(sig.clone(),rows.get(sig).cloned().unwrap_or_default())).collect::<SourceCandidates>();
  let bytes=candidate_extent(&completed)?.saturating_add(completed.len()as u64*64);
  if cache.used.saturating_add(bytes)>cache.limit{for p in std::mem::take(&mut cache.partials).into_values(){cache.used=cache.used.saturating_sub(p.bytes);}}
  if cache.used.saturating_add(bytes)<=cache.limit{cache.used+=bytes;cache.completed.extend(completed);}
 }else{
  let bytes=candidate_extent(&rows)?.saturating_add(128);if cache.used.saturating_add(bytes)<=cache.limit{cache.used+=bytes;cache.partials.insert(key,PartialInventory{attempted_grant:requested_grant,rows,bytes});}
 }
 Ok(InventoryRead{candidates:result,complete})
}
fn scan_inventory(scene:&Value,live:&Live,docs:&Docs,wanted:&BTreeSet<(String,usize)>,owner_roles:Option<&BTreeMap<String,Value>>,work:&mut u64,c:&AtomicBool)->Result<SourceCandidates,String>{
    let mut out=BTreeMap::new();
    if scene["candidateProjectionOnly"]==true{return Ok(out);}
    let worlds=scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let hypotheses=scene["semanticHypotheses"].as_array().into_iter().flatten().filter_map(|h|h["id"].as_str().map(|id|(id,h))).collect::<BTreeMap<_,_>>();
    for world in worlds{
        let Some(wid)=world["conditionalSceneInterpretationId"].as_str()else{continue;};
        let selected=|key:&str,flag:&str,id:&str|world[key].as_array().into_iter().flatten().any(|r|r["actualSourceRelationId"]==id&&r[flag]==true);
        for row in world["actualConditionalMeaningAssignments"].as_array().into_iter().flatten(){
            stop(c)?;if *work==0{break;}*work-=1;
            let Some(h)=row["conditionalChosenSemanticHypothesisId"].as_str().and_then(|id|hypotheses.get(id).copied())else{continue;};
            let(Some(p),Some(args))=(h["predicate"].as_str(),h["subjects"].as_array())else{continue;};
            if !wanted.contains(&(p.to_owned(),args.len()))||h["counterRelations"].as_array().is_some_and(|v|!v.is_empty())||!h["conditionalReferenceRelations"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|id|selected("actualConditionalSourceRecurrenceAssignments","conditionalSharedSourceRecurrenceSelected",id))||
                !h["modelSourceEvidenceRelations"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|id|selected("actualConditionalCrossModalAssignments","conditionalSourceAssociationSelected",id)){continue;}
            if args.iter().any(|a|a.as_str().and_then(|id|anchor(scene,id,live,docs)).is_none()){continue;}
            let mut proof=vec![h.clone()];
            for id in h["conditionalReferenceRelations"].as_array().into_iter().flatten().chain(h["modelSourceEvidenceRelations"].as_array().into_iter().flatten()).filter_map(Value::as_str){proof.push(scene["relations"][id].clone());}
            let Some(refs)=refs_of(&json!(proof),live,docs)else{continue;};
            let roots=refs.iter().filter_map(|v|v["sourceRoot"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
            add(&mut out,Atom{predicate:p.into(),arguments:args.clone(),negative:h["negative"]==true},refs,roots,Some(wid.into()),"selected-original-source-semantic-proposition",hash(h),false,wanted);
        }
    }
    // Exact measured geometry/order remains in its original domain. A
    // temporal adjacency never licenses a causal or physical interpretation.
    for(id,r)in scene["relations"].as_object().into_iter().flatten(){
        stop(c)?;if *work==0{break;}*work-=1;
        if !matches!(r["status"].as_str(),Some("measured"|"derived")){continue;}
        let (Some(a),Some(b))=(r["from"].as_str(),r["to"].as_str())else{continue;};
        if scene["occurrences"][a]["scope"]!=scene["occurrences"][b]["scope"]{continue;}
        let forms=match r["relation"].as_str().unwrap_or(""){
            "leftOf"=>vec![("left_of",false),("right_of",true)],
            "above"=>vec![("above",false),("below",true)],
            "contains"=>vec![("contains",false),("inside",true)],
            "earlierThan"=>vec![("before",false),("after",true)],
            "overlaps"=>vec![("overlaps",false),("overlaps",true)],
            "disjoint"=>vec![("disjoint",false),("disjoint",true)],
            _=>continue,
        };
        if !forms.iter().any(|(p,_)|wanted.contains(&(p.to_string(),2))){continue;}
        let (Some(x),Some(y))=(anchor(scene,a,live,docs),anchor(scene,b,live,docs))else{continue;};
        let Some(rr)=r["sourceFacts"].as_array().filter(|xs|!xs.is_empty()&&xs.iter().all(|v|reference_valid(live,v,docs)))else{continue;};
        let Some(refs)=refs_of(&json!([rr,x,y]),live,docs)else{continue;};
        let roots=refs.iter().filter_map(|v|v["sourceRoot"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
        for(p,reverse)in forms{
            let args=if reverse{vec![json!(b),json!(a)]}else{vec![json!(a),json!(b)]};
            let atom=Atom{predicate:p.into(),arguments:args,negative:false};
            add(&mut out,atom.clone(),refs.clone(),roots.clone(),None,"measured-source-coordinate-relation",id.clone(),false,wanted);
            for w in worlds{
                let Some(wid)=w["conditionalSceneInterpretationId"].as_str()else{continue;};
                if !w["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten().any(|r|r["conditionalSharedSourceRecurrenceSelected"]==true&&r["actualSourceRelationId"].as_str().is_some_and(|rid|{let e=&scene["relations"][rid];e["from"]==a||e["to"]==a||e["from"]==b||e["to"]==b})){continue;}
                if *work==0{break;}*work-=1;
                add(&mut out,atom.clone(),refs.clone(),roots.clone(),Some(wid.into()),"measured-source-coordinate-relation-under-conditional-reference",id.clone(),false,wanted);
            }
        }
    }
    // Current original source-specific signed owner meaning, including
    // lease-local Elysium attribution, may revise a conditional source
    // goal. Independently reopen the exact active correction records and
    // every original source fact; no class/physical truth or durable
    // learning follows from the owner's attributed role.
    if wanted.contains(&("instance_of".into(),2))||wanted.contains(&("type".into(),2)){
     let actual=owner_roles;
     for (id,o) in scene["occurrences"].as_object().into_iter().flatten(){for r in o["sourceAttributes"].as_array().into_iter().flatten().filter_map(|a|a.get("actualOwnerAttributedSourceRoleCorrection")){
      stop(c)?;if *work==0{return Ok(out);}*work-=1;
      let(Some(label),Some(source),Some(text),Some(correction))=(r["actualOwnerAttributedRolePhrase"].as_str(),r["actualOriginalOwnerUtteranceSource"].as_str(),r["actualOriginalOwnerUtterance"].as_str(),r["actualSourceRoleCorrectionId"].as_str())else{continue;};
      let Some(proof)=actual.and_then(|rows|rows.get(correction)).filter(|v|v["actualOriginalOwnerRoleRevision"]==*r&&v["actualSourceConditionalGoalAssessmentOnly"]==true&&v["durableLearningOrWorldFactAuthorized"]==false)else{continue;};
      if !live.roots.contains(source)||r["actualOriginalOwnerUtteranceSha256"]!=exact_hash(text)||r["actualOriginalSourceOccurrenceId"]!=id.as_str()||r["actualExactOriginalSourceOccurrenceDigest"]!=occurrence_pin(o)||anchor(scene,id,live,docs).is_none(){continue;}
      let Some(refs)=refs_of(&json!([o["sourceFacts"],proof["actualExactOriginalRoleCorrectionFactReferences"]]),live,docs).filter(|r|!r.is_empty())else{continue;};
      let mut roots=refs.iter().filter_map(|v|v["sourceRoot"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();roots.insert(source.into());if !roots.is_subset(&live.roots){continue;}
      for predicate in ["instance_of","type"]{add(&mut out,Atom{predicate:predicate.into(),arguments:vec![json!(id),json!(label)],negative:r["actualOwnerAttributedRoleNegativePolarity"]==true},refs.clone(),roots.clone(),None,"exact-owner-attributed-source-role-revision-not-world-fact",hash(proof),false,wanted);}
     }}
    }
    // Use the ordinary conditional native proof inventory, including
    // cross-coordinate/source inference. A proof receipt with an expired
    // source or no exact live original premise cannot revise an episode.
    let live_worlds=scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten()
        .filter_map(|r|r["conditionalSceneInterpretationId"].as_str()).collect::<BTreeSet<_>>();
    for w in scene["actualSourceConditionedHigherOrderReasoning"]["actualConditionalSourceWorldProofs"].as_array().into_iter().flatten(){
        let Some(world)=w["actualConditionalSceneInterpretationId"].as_str().filter(|x|live_worlds.contains(*x)||*x=="measured-source-only"&&live_worlds.is_empty())else{continue;};
        for r in w["actualConditionalHigherOrderConclusions"].as_array().into_iter().flatten().chain(w["actualCurrentGoalConditionedNativePremiseProofs"].as_array().into_iter().flatten()).chain(w["actualRetainedPriorGoalSourceProofs"].as_array().into_iter().flatten()){
            stop(c)?;if *work==0{return Ok(out);}*work-=1;
            let Ok(a)=serde_json::from_value::<Atom>(r["actualConditionalInferredAtom"].clone())else{continue;};
            if !wanted.contains(&(a.predicate.clone(),a.arguments.len())){continue;}
            let roots=strings(&r["actualOriginalProofSourceRoots"]);
            if roots.is_empty()||!roots.is_subset(&live.roots){continue;}
            let Some(refs)=refs_of(r,live,docs)else{continue;};
            if refs.is_empty(){continue;}
            let bound=strings(&r["actualBoundSourceOccurrenceIds"]);
            if bound.is_empty()||bound.iter().any(|id|anchor(scene,id,live,docs).is_none()){continue;}
            add(&mut out,a,refs,roots,Some(world.into()),"conditional-ordinary-native-source-proof",hash(r),r["actualOpposingProofInSameConditionalWorld"]==true,wanted);
        }
    }
    Ok(out)
}

fn match_domain(scene:&Value,domain:&Value,actual:&str,world:Option<&str>,live:&Live,docs:&Docs)->Option<Vec<Value>>{
    let current=anchor(scene,actual,live,docs)?;
    for old in domain.as_array().into_iter().flatten(){
        if old["actualOriginalSourceOccurrenceId"]==actual&&old["actualSourceOccurrenceDigest"]==current["actualSourceOccurrenceDigest"]{
            return Some(vec![]);
        }
    }
    // A selected *conditional* recurrence admits a later role reference as
    // a candidate, not identical physical objects. Both original anchors
    // must revalidate in the current canonical scene and original facts.
    let wid=world?;
    let world=scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array()?.iter().find(|r|r["conditionalSceneInterpretationId"]==wid)?;
    for old in domain.as_array().into_iter().flatten(){
        let Some(id)=old["actualOriginalSourceOccurrenceId"].as_str()else{continue;};
        if anchor(scene,id,live,docs).is_none_or(|v|v["actualSourceOccurrenceDigest"]!=old["actualSourceOccurrenceDigest"]){continue;}
        for r in world["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten(){
            if r["conditionalSharedSourceRecurrenceSelected"]!=true{continue;}
            let Some(rid)=r["actualSourceRelationId"].as_str()else{continue;};
            let rel=&scene["relations"][rid];
            if rel["relation"]!="roleRecurrence"||!(rel["from"]==id&&rel["to"]==actual||rel["from"]==actual&&rel["to"]==id){continue;}
            let Some(refs)=rel["sourceFacts"].as_array().filter(|r|!r.is_empty()&&r.iter().all(|x|reference_valid(live,x,docs)))else{continue;};
            return Some(refs.clone());
        }
    }
    None
}
fn matching(scene:&Value,goal:&Value,candidate:&Candidate,live:&Live,docs:&Docs)->Option<Vec<Value>>{
    let a:Atom=serde_json::from_value(goal["actualOriginalNativeGoalAtom"].clone()).ok()?;
    if a.predicate!=candidate.atom.predicate||a.arguments.len()!=candidate.atom.arguments.len(){return None;}
    let domains=goal["actualOriginalArgumentAnchorDomains"].as_array()?;
    let mut bindings=BTreeMap::<String,Value>::new();let mut anchored=false;let mut refs=candidate.refs.clone();
    for(i,(q,v))in a.arguments.iter().zip(&candidate.atom.arguments).enumerate(){
        let domain=&domains[i];
        if let Some(name)=variable(q){if bindings.get(name).is_some_and(|p|p!=v){return None;}bindings.insert(name.into(),v.clone());}
        if domain.as_array().is_some_and(|d|!d.is_empty()){
            let id=v.as_str()?;refs.extend(match_domain(scene,domain,id,candidate.world.as_deref(),live,docs)?);anchored=true;
        }else if variable(q).is_none()&&q!=v{return None;}
    }
    if !anchored{return None;}
    refs.sort_by_key(hash);refs.dedup();Some(refs)
}
fn disposition(rows:&[(&Candidate,Vec<Value>)],goal:&Atom)->&'static str{
    if rows.iter().any(|(r,_)|r.contested){return "competing-source-polarities";}
    let support=rows.iter().any(|(r,_)|r.atom.negative==goal.negative);
    let oppose=rows.iter().any(|(r,_)|r.atom.negative!=goal.negative);
    match(support,oppose){(true,true)=>"competing-source-polarities",(true,false)=>"conditionally-supported",(false,true)=>"conditionally-opposed",_=>"source-goal-unresolved"}
}
fn scalar_answers(scene:&Value,rows:&[(&Candidate,Vec<Value>)],goal:&Atom)->BTreeSet<String>{
    let mut alternatives=BTreeSet::new();
    for(r,_)in rows{
        let mut values=BTreeMap::<String,Value>::new();
        for(q,v)in goal.arguments.iter().zip(&r.atom.arguments){
            let Some(name)=variable(q)else{continue;};
            if v.as_str().is_some_and(|id|scene["occurrences"][id].is_object()||id.starts_with("source-semantic-event:")){continue;}
            if v.is_boolean()||v.is_number()||v.is_string(){values.insert(name.into(),v.clone());}
        }
        if !values.is_empty(){alternatives.insert(hash(&json!([r.atom.negative,values])));}
    }
    alternatives
}
fn role_text(scene:&Value,id:&str)->String{
    let o=&scene["occurrences"][id];
    let cues=o["sourceCues"].as_array().into_iter().flatten().filter(|x|crate::cognition::workspace::visual_context_graph::source_identity_cue_can_name(o,x)&&
        x["sourceFacts"].as_array().is_some_and(|a|!a.is_empty())&&x["authority"].as_str().is_some_and(|a|!a.contains("hypothesis")&&!a.contains("conditional")&&!a.contains("candidate")))
        .filter_map(|x|x["text"].as_str()).collect::<BTreeSet<_>>();
    if cues.len()==1{return cues.iter().next().copied().unwrap_or("source region").into();}
    if let Some(b)=o["normalizedBounds"].as_array().filter(|v|v.len()==4){
        if let(Some(x),Some(y),Some(a),Some(d))=(b[0].as_f64(),b[1].as_f64(),b[2].as_f64(),b[3].as_f64()){return format!("source region near ({:.2}, {:.2})",(x+a)/2.,(y+d)/2.);}
    }
    if let(Some(a),Some(b))=(o["sourceInterval"]["start"].as_i64(),o["sourceInterval"]["end"].as_i64()){return format!("source interval {a}–{b}");}
    "the source-bound participant".into()
}
fn surface(scene:&Value,goal:&Atom,candidate:&Candidate)->Value{
    let mut atom=candidate.atom.clone();
    for(i,v)in atom.arguments.iter_mut().enumerate(){
        let Some(id)=v.as_str().filter(|id|scene["occurrences"][*id].is_object())else{continue;};
        let name=goal.arguments.get(i).and_then(Value::as_str).filter(|x|scene["occurrences"][*x].is_null());
        *v=json!(name.map(str::to_owned).unwrap_or_else(||role_text(scene,id)));
    }
    json!(atom)
}
fn graph_owner_assertion(g:&crate::cognition::semantic::meaning_graph::MeaningGraph,source:&str,sha:&str,pin:&str,id:&str,atom:&Atom)->bool{
 use crate::cognition::semantic::meaning_graph::{Admission,Expression,Modality,Qualification,ScopeMode,SpeechForce};
 let Some(p)=g.sources.get(pin)else{return false;};let Some(n)=g.expressions.get(id)else{return false;};
 if p.root!=source||p.modality!=Modality::OwnerUtterance||p.sha256.as_deref()!=Some(sha)||n.qualification!=Qualification::ExplicitOwnerStatement||n.scope.mode!=ScopeMode::NativeContext||n.scope.original_source.as_deref()!=Some(source)||!n.source_pins.contains(pin){return false;}
 let Expression::Speech{force,content,original_act}=&n.expression else{return false;};if !matches!(force,SpeechForce::Assert|SpeechForce::Correct)||original_act!="assert"{return false;}
 g.alternatives.iter().any(|a|a.expression==id&&a.original_source_pin==pin&&a.admission==Admission::IndependentlyAdmitted)&&g.exact_atoms(content).is_some_and(|atoms|atoms.contains(atom))
}
fn current_ephemeral_owner_assertion(s:&Interaction,g:&crate::cognition::semantic::meaning_graph::MeaningGraph,goal:&Atom)->Option<Value>{
 let lease=crate::cognition::workspace::meaning_context::ephemeral_elysium_context(s)?;
 if s.meaning["act"]!="assert"||goal.arguments.iter().any(|v|variable(v).is_some()){return None;}
 let sha=exact_hash(&s.text);let mut rows=Vec::new();let mut seen=BTreeSet::<String>::new();
 for a in &g.alternatives{let Some(pin)=g.sources.get(&a.original_source_pin)else{continue;};if pin.root!=s.source||pin.sha256.as_deref()!=Some(sha.as_str()){continue;}
  let Some(node)=g.expressions.get(&a.expression)else{continue;};let crate::cognition::semantic::meaning_graph::Expression::Speech{content,..}=&node.expression else{continue;};
  for atom in g.exact_atoms(content).into_iter().flatten(){if atom.predicate!=goal.predicate||atom.arguments!=goal.arguments||!s.meaning["atoms"].as_array().is_some_and(|rows|rows.contains(&json!(atom)))||!graph_owner_assertion(g,&s.source,&sha,&a.original_source_pin,&a.expression,&atom){continue;}
   let key=hash(&json!([atom,a.expression,a.original_source_pin]));if seen.insert(key){rows.push(json!({"actualNativeOwnerAssertionExpression":a.expression,"actualOriginalOwnerUtterancePin":a.original_source_pin,"actualSignedOwnerAttributedAtom":atom}));}
  }
 }
 if rows.is_empty(){return None;}Some(json!({"schema":"asterion.control.same-lease-native-attributed-goal-revision/1","actualOriginalOwnerSource":s.source,"actualOriginalOwnerSourceSha256":sha,"actualOriginalSourcePacketLease":lease,"actualNativeProjectIdentity":crate::cognition::workspace::meaning_context::project_identity(s),"actualExactNativeOwnerAssertionWitnesses":rows,"actualOriginalOwnerAttributionNotObservedWorldProof":true,"durableLearningOrExternalExecutionAuthorized":false}))
}
fn valid_ephemeral_owner_assertion(s:&Interaction,g:&crate::cognition::semantic::meaning_graph::MeaningGraph,receipt:&Value,goal:&Atom)->bool{
 let Some(lease)=crate::cognition::workspace::meaning_context::ephemeral_elysium_context(s)else{return false;};let(Some(source),Some(sha))=(receipt["actualOriginalOwnerSource"].as_str(),receipt["actualOriginalOwnerSourceSha256"].as_str())else{return false;};
 if receipt["schema"]!="asterion.control.same-lease-native-attributed-goal-revision/1"||receipt["actualOriginalSourcePacketLease"]!=lease||receipt["actualNativeProjectIdentity"]!=json!(crate::cognition::workspace::meaning_context::project_identity(s))||receipt["actualOriginalOwnerAttributionNotObservedWorldProof"]!=true||receipt["durableLearningOrExternalExecutionAuthorized"]!=false||!crate::cognition::workspace::meaning_context::contextual_owner_source(s,source){return false;}
 receipt["actualExactNativeOwnerAssertionWitnesses"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|r|{
  let(Ok(atom),Some(pin),Some(id))=(serde_json::from_value::<Atom>(r["actualSignedOwnerAttributedAtom"].clone()),r["actualOriginalOwnerUtterancePin"].as_str(),r["actualNativeOwnerAssertionExpression"].as_str())else{return false;};
  atom.predicate==goal.predicate&&atom.arguments==goal.arguments&&graph_owner_assertion(g,source,sha,pin,id,&atom)
 }))
}
fn current_assertion<'a>(s:&'a Interaction,goal:&Atom)->Option<&'a Fact>{
    // An ordinary authored statement can revise an earlier *attributed
    // semantic claim*. It must concern the exact native literals, not a
    // similarly named visual role or an unbound variable.
    if s.meaning["act"]!="assert"||goal.arguments.iter().any(|v|variable(v).is_some()){return None;}
    s.knowledge.bases.iter().find(|f|f.valid.contains(s.time)&&f.sources.iter().any(|r|r==&s.source)&&
        f.atom.predicate==goal.predicate&&f.atom.arguments==goal.arguments&&
        s.meaning["atoms"].as_array().is_some_and(|v|v.iter().any(|a|a==&json!(f.atom)))&&
        !f.epistemic.conditional())
}
fn new_goals(s:&Interaction,live:&Live,scene:&Value,docs:&Docs,work:&mut u64,c:&AtomicBool)->Result<Vec<Value>,String>{
    let mut out=vec![];
    if scene["candidateProjectionOnly"]==true{return Ok(out);}
    for g in scene["actualSourceConditionedGoalAttention"]["actualSourceGoalObligations"].as_array().into_iter().flatten(){
        stop(c)?;if *work==0{break;}*work-=1;
        let scope=&g["actualOriginalPreparedNativeSourceScope"];let m=&scope["actualOriginalNativeClauseMeaning"];
        if !matches!(m["act"].as_str(),Some("query"|"count-query"|"alternative-query"|"compare-query"|"comparison-query")){continue;}
        let(Some(a),Some(b),Some(text))=(scope["actualOriginalObjectiveSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok()),
            scope["actualOriginalObjectiveSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok()),scope["actualOriginalObjectiveClause"].as_str())else{continue;};
        if s.text.get(a..b)!=Some(text)||scope["actualOriginalObjectiveClauseSha256"]!=exact_hash(text){continue;}
        let native=&g["actualNativeGoalObligation"];
        let Ok(atom)=serde_json::from_value::<Atom>(native.clone())else{continue;};
        if atom.validate(false).is_err()||!m["atoms"].as_array().is_some_and(|v|v.contains(native)){continue;}
        let Some(alts)=g["actualSourceArgumentAlternatives"].as_array().filter(|v|v.len()==atom.arguments.len())else{continue;};
        let mut roots=BTreeSet::from([s.source.clone()]);let mut domains=vec![];
        for options in alts{
            let anchors=options.as_array().into_iter().flatten().filter_map(Value::as_str).filter_map(|id|anchor(scene,id,live,docs)).collect::<Vec<_>>();
            // Missing original references do not broaden the candidate domain.
            if anchors.len()!=options.as_array().map_or(0,Vec::len){domains.clear();break;}
            for a in &anchors{if let Some(root)=a["actualOriginalSourceRoot"].as_str(){roots.insert(root.into());}for r in a["actualExactSourceFactReferences"].as_array().into_iter().flatten(){if let Some(root)=r["sourceRoot"].as_str(){roots.insert(root.into());}}}
            domains.push(anchors);
        }
        if domains.len()!=atom.arguments.len()||domains.iter().all(Vec::is_empty){continue;}
        let supported=g["actualConditionalSupportingWitnesses"].as_array().is_some_and(|v|!v.is_empty());
        let opposed=g["actualConditionalOpposingWitnesses"].as_array().is_some_and(|v|!v.is_empty());
        let state=match(supported,opposed){(true,true)=>"competing-source-polarities",(true,false)=>"conditionally-supported",(false,true)=>"conditionally-opposed",_=>"source-goal-unresolved"};
        let id=hash(&json!([s.source,g["actualGoalObligationId"],native,domains]));
        out.push(json!({"actualNativeGoalEpisodeId":id,"actualOriginalGoalSource":s.source,"actualOriginalGoalSourceSha256":exact_hash(&s.text),
            "actualOriginalGoalSpan":[a,b],"actualAbsoluteOriginalGoalSpan":[s.source_text_origin_offset.saturating_add(a as u64),s.source_text_origin_offset.saturating_add(b as u64)],"actualOriginalGoalSourceRoots":roots,"actualOriginalNativeGoalAtom":native,
            "actualOriginalNativeClauseMeaning":{"act":m["act"],"atoms":m["atoms"],"unresolvedReferences":m["unresolvedReferences"]},
            "actualOriginalArgumentAnchorDomains":domains,"actualLastSourceGoalDisposition":state,
            "actualGoalProofNotPhysicalStateOrCompleteCompoundAnswer":true}));
    }
    Ok(out)
}
fn lifecycle_blocked(s:&Interaction,r:&Value)->bool{let Some(source)=r["actualOriginalGoalSource"].as_str()else{return false;};let span=if r["actualAbsoluteOriginalGoalSpan"].is_array(){&r["actualAbsoluteOriginalGoalSpan"]}else{&r["actualOriginalGoalSpan"]};super::dialogue::live_inquiry_episode_lifecycle_blocked(s,source,span,&r["actualOriginalNativeClauseMeaning"]["atoms"])}
pub(super) fn advance(s:&Interaction,live:&Live,scene:&Value,answer:&str,grant:&Value,cache:&mut SharedProofInventory,c:&AtomicBool)->Result<(Vec<Need>,Value),String>{
    let docs=s.evidence.explanatory_document_refs().unwrap_or_default();
    let mut records=retained(s,live,&docs);let mut work=grant["work"].as_u64().unwrap_or(4096)/8;
    let mut fresh_work=work/4;let initial_fresh=fresh_work;
    let fresh=new_goals(s,live,scene,&docs,&mut fresh_work,c)?;
    work=work.saturating_sub(initial_fresh.saturating_sub(fresh_work));
    let wanted=records.iter().filter(|r|!lifecycle_blocked(s,r)).filter_map(|r|serde_json::from_value::<Atom>(r["actualOriginalNativeGoalAtom"].clone()).ok()).map(|a|(a.predicate,a.arguments.len())).collect::<BTreeSet<_>>();
    let mut inventory_work=work/2;let initial=inventory_work;
    let read=inventory(s,scene,live,&docs,&wanted,cache,&mut inventory_work,c)?;let inventory_complete=read.complete;let candidates=read.candidates;
    work=work.saturating_sub(initial.saturating_sub(inventory_work));
    let mut needs=vec![];let mut deferred=usize::from(!inventory_complete);
    let ephemeral_graph=if !records.is_empty()&&s.meaning["act"]=="assert"&&crate::cognition::workspace::meaning_context::ephemeral_elysium_context(s).is_some(){crate::cognition::workspace::meaning_context::retained(s).ok().flatten()}else{None};
    for record in &mut records{
        stop(c)?;if lifecycle_blocked(s,record){continue;}if work==0{deferred+=1;continue;}work-=1;
        let Ok(goal)=serde_json::from_value::<Atom>(record["actualOriginalNativeGoalAtom"].clone())else{continue;};
        let mut matches=Vec::new();let mut assessment_complete=inventory_complete;
        for candidate in candidates.get(&(goal.predicate.clone(),goal.arguments.len())).into_iter().flatten(){
            if work==0{assessment_complete=false;break;}work-=1;
            if let Some(r)=matching(scene,record,candidate,live,&docs){matches.push((candidate,r));}
        }
        let old=record["actualLastSourceGoalDisposition"].as_str().unwrap_or("source-goal-unresolved").to_owned();
        if !assessment_complete{deferred+=1;}
        let observed=disposition(&matches,&goal);
        let retain_opposing_prior=!assessment_complete&&matches!((old.as_str(),observed),("conditionally-supported","conditionally-opposed")|("conditionally-opposed","conditionally-supported"));
        let new=if retain_opposing_prior{"competing-source-polarities"}else{observed};
        let mut scalar=scalar_answers(scene,&matches,&goal);
        let previous_scalar=strings(&record["actualLastSourceGoalScalarAnswerAlternatives"]);
        let scalar_revision=!scalar.is_empty()&&!previous_scalar.is_empty()&&scalar.is_disjoint(&previous_scalar);
        if !assessment_complete&&!scalar.is_empty(){scalar.extend(previous_scalar);}
        // No proof in a later projection is not a retraction. Only an
        // actual new signed source proof can revise an established goal.
        if new!="source-goal-unresolved"&&(new!=old||scalar_revision)&&!(old=="competing-source-polarities"&&new!="competing-source-polarities"){
            let mut proof_roots=strings(&record["actualOriginalGoalSourceRoots"]);
            let mut refs=vec![];for(r,f)in &matches{proof_roots.extend(r.roots.iter().cloned());refs.extend(f.iter().cloned());}
            let prior_proof=if retain_opposing_prior{proof_roots.extend(strings(&record["actualLastSourceProofRoots"]));refs.extend(record["actualLastSourceProofFactReferences"].as_array().into_iter().flatten().filter(|v|reference_valid(live,v,&docs)).cloned());record["actualLastNativeSourceGoalProofDigest"].clone()}else{Value::Null};
            refs.sort_by_key(hash);refs.dedup();
            let proof_pins=matches.iter().map(|(r,_)|r.witness.clone()).collect::<BTreeSet<_>>();
            let representative=matches.first().map(|(r,_)|*r);
            if let Some(r)=representative{
                let atom=surface(scene,&goal,r);
                let mut local=grant.clone();local["work"]=json!(work/4);
                let realized=match dialogue::realize_document_conclusion(s,&atom,&local,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None}.unwrap_or_else(||format!("{}{}: {}",if atom["negative"]==true{"not "}else{""},goal.predicate.replace('_'," "),atom["arguments"].as_array().into_iter().flatten().map(|v|v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string())).collect::<Vec<_>>().join(", ")));
                let statement=realized.trim().trim_end_matches(['.','。']);
                let mut text=match(s.language.as_str(),new){
                    ("fr","competing-source-polarities")=>format!("Pour la question précédente, les sources donnent maintenant des indications opposées sur {statement}. L’interprétation reste ouverte."),
                    ("de","competing-source-polarities")=>format!("Zur früheren Frage liegen jetzt gegensätzliche Quellenhinweise vor: {statement}. Die Deutung bleibt offen."),
                    ("ja","competing-source-polarities")=>format!("以前の質問について、資料には相反する根拠があります：{statement}。解釈は未確定です。"),
                    (_,"competing-source-polarities")=>format!("Regarding the earlier question, source evidence now supports competing answers about {statement}. The interpretation remains unresolved."),
                    ("fr",_)=>format!("Pour la question précédente, la nouvelle preuve de source permet cette réponse conditionnelle : {statement}."),
                    ("de",_)=>format!("Zur früheren Frage erlaubt die neu ausgewertete Quelle diese bedingte Antwort: {statement}."),
                    ("ja",_)=>format!("以前の質問について、今回の資料から条件付きの回答が得られました：{statement}。"),
                    _=>format!("Regarding part of the earlier question, the newly interpreted source conditionally supports: {statement}."),
                };
                if !assessment_complete{text.push_str(match s.language.as_str(){"fr"=>" D’autres interprétations de la source restent à examiner.","de"=>" Weitere Quellendeutungen sind noch nicht geprüft.","ja"=>" ほかの資料解釈は未確認です。",_=>" Other source alternatives remain unexamined."});}
                let key=need_key("native-continuing-source-goal-revision",record["actualNativeGoalEpisodeId"].as_str().unwrap_or(""),&json!([new,proof_pins]));
                let current_same=s.meaning["atoms"].as_array().is_some_and(|a|a.contains(&json!(goal)));
                if !current_same&&!statement.is_empty()&&!answer.contains(statement){needs.push(Need{key,source:record["actualOriginalGoalSource"].as_str().unwrap_or("").into(),
                    text,kind:"native-continuing-source-goal-revision".into(),roots:proof_roots.iter().cloned().chain(std::iter::once(s.source.clone())).collect(),
                    refs:refs.iter().filter(|r|live.valid_ref(r)).cloned().collect(),score:13});}
                record["actualLastSourceGoalDisposition"]=json!(new);record["actualLastSourceGoalProofInventoryComplete"]=json!(inventory_complete);record["actualLastSourceGoalReferenceAssessmentComplete"]=json!(assessment_complete);record["actualCompetingPriorExactSourceGoalProofDigest"]=prior_proof.clone();
                record["actualLastNativeSourceGoalProofDigest"]=json!(hash(&json!([proof_pins,refs,prior_proof])));
                record["actualLastSourceProofFactReferences"]=json!(refs);
                record["actualLastSourceProofRoots"]=json!(proof_roots);
                record["actualLastSourceGoalResolutionQualifications"]=json!(matches.iter().map(|(r,_)|r.qualification).collect::<BTreeSet<_>>());
            }
        }
        if !scalar.is_empty(){record["actualLastSourceGoalScalarAnswerAlternatives"]=json!(scalar);}
        if let Some(f)=current_assertion(s,&goal){
            let next=if f.atom.negative==goal.negative{"owner-attributed-support"}else{"owner-attributed-opposition"};
            if record["actualLastOrdinaryNativeAttributedGoalRevision"]!=hash(&json!(f)){
                record["actualLastOrdinaryNativeAttributedGoalRevision"]=json!(hash(&json!(f)));
                record["actualLastOrdinaryNativeAttributedGoalDisposition"]=json!(next);
                record["actualLastOrdinaryNativeAttributedGoalAtom"]=json!(f.atom);
                record["actualLastOrdinaryNativeAttributedGoalSource"]=json!(s.source);
                record["actualLastOrdinaryNativeAttributedGoalProof"]=Value::Null;
                // Keep the new assertion distinct from original visual proof.
                // Its current utterance is already being answered, so do not
                // repeat a source initiative merely for acknowledging it.
            }
        }else if let Some(proof)=ephemeral_graph.as_ref().and_then(|g|current_ephemeral_owner_assertion(s,g,&goal)){
            let signed=proof["actualExactNativeOwnerAssertionWitnesses"].as_array().into_iter().flatten().filter_map(|r|serde_json::from_value::<Atom>(r["actualSignedOwnerAttributedAtom"].clone()).ok()).collect::<Vec<_>>();
            let support=signed.iter().any(|a|a.negative==goal.negative);let oppose=signed.iter().any(|a|a.negative!=goal.negative);
            let next=match(support,oppose){(true,true)=>"competing-owner-attributed-support-and-opposition",(true,false)=>"owner-attributed-support",(false,true)=>"owner-attributed-opposition",_=>"owner-attributed-source-unresolved"};
            let revision=hash(&proof);
            if record["actualLastOrdinaryNativeAttributedGoalRevision"]!=revision{
                record["actualLastOrdinaryNativeAttributedGoalRevision"]=json!(revision);record["actualLastOrdinaryNativeAttributedGoalSource"]=json!(s.source);record["actualLastOrdinaryNativeAttributedGoalDisposition"]=json!(next);
                record["actualLastOrdinaryNativeAttributedGoalAtom"]=if support&&oppose{Value::Null}else{signed.first().map(|a|json!(a)).unwrap_or(Value::Null)};record["actualLastOrdinaryNativeAttributedGoalProof"]=proof;
            }
        }
    }
    let mut seen=records.iter().filter_map(|r|r["actualNativeGoalEpisodeId"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
    for r in fresh{if r["actualNativeGoalEpisodeId"].as_str().is_some_and(|id|seen.insert(id.into())){records.push(r);}}
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/48;
    while !records.is_empty()&&crate::cognition::engineering::resident_bytes(&json!(records))?.saturating_mul(2)>memory{records.remove(0);deferred+=1;}
    let records=json!(records);
    Ok((needs,json!({"schema":SCHEMA,"digest":hash(&records),"records":records,
        "actualSourceGoalEpisodesDeferredOrRetired":deferred,"actualCurrentSourceProofInventoryComplete":inventory_complete,"sameNativeGoalContextForElysiumAndOrdinaryDialogue":true,
        "newObservationOrExecutionAuthorized":false})))
}
/// A prior unresolved source goal remains a candidate for an ordinary
/// elliptical follow-up only while *every* retained occurrence anchor is
/// present at the same exact source digest. No selected binding is invented.
pub(super) fn contextual_templates(s:&Interaction,live:&Live,scene:&Value)->Vec<Value>{
    let Ok(docs)=s.evidence.explanatory_document_refs()else{return vec![];};
    let records=retained(s,live,&docs);let mut by_scope=BTreeMap::<String,Value>::new();
    for record in records{
        let refs=record["actualOriginalArgumentAnchorDomains"].as_array().into_iter().flatten().flat_map(|a|a.as_array().into_iter().flatten()).collect::<Vec<_>>();
        if refs.is_empty()||refs.iter().any(|a|a["actualOriginalSourceOccurrenceId"].as_str().and_then(|id|anchor(scene,id,live,&docs)).is_none_or(|r|r["actualSourceOccurrenceDigest"]!=a["actualSourceOccurrenceDigest"])){continue;}
        let key=hash(&json!([record["actualOriginalGoalSource"],record["actualOriginalGoalSpan"],record["actualOriginalNativeClauseMeaning"]]));
        let row=by_scope.entry(key).or_insert_with(||json!({"actualOriginalNativeClauseMeaning":record["actualOriginalNativeClauseMeaning"],
            "actualOriginalQueryClaimScope":{"actualOriginalObjectiveSpan":record["actualOriginalGoalSpan"],"actualRetainedSourceGoalEpisodeNotEstablishedAnswer":true},
            "actualOriginalQuerySource":{"actualPriorOriginalOwnerSource":record["actualOriginalGoalSource"],"actualPriorOriginalOwnerSha256":record["actualOriginalGoalSourceSha256"]},
            "actualExactOriginalOccurrenceReferences":[]}));
        if let Some(array)=row["actualExactOriginalOccurrenceReferences"].as_array_mut(){for r in refs{if !array.contains(r){array.push(r.clone());}}}
    }
    by_scope.into_values().collect()
}
/// Only original unresolved source goal episodes are eligible for selective
/// reactivation in the ordinary native source reasoner; this is not new
/// intent, a prior answer, or a request to obtain more observations.
pub(super) fn active_original_goal_records(s:&Interaction,live:&Live)->Vec<Value>{
    let Ok(docs)=s.evidence.explanatory_document_refs()else{return vec![];};
    retained(s,live,&docs).into_iter().rev().filter(|r|!lifecycle_blocked(s,r)&&r["actualOriginalGoalSource"]!=s.source&&matches!(r["actualLastSourceGoalDisposition"].as_str(),None|Some("source-goal-unresolved"|"competing-source-polarities"))).collect()
}
/// Independently surviving owner goals are not erased by retirement of an
/// unrelated camera or voice observation. A retired proof becomes an
/// unresolved goal again, never a previously established answer.
pub(super) fn surviving(s:&Interaction,live:&Live,removed:&BTreeSet<String>)->Value{
 let Ok(docs)=s.evidence.explanatory_document_refs()else{return Value::Null;};let before=&s.discourse[FIELD];let mut records=retained(s,live,&docs);
 for r in &mut records{if !strings(&r["actualLastSourceProofRoots"]).is_disjoint(removed)||!value_disjoint(&r["actualLastSourceProofFactReferences"],removed){r["actualLastSourceGoalDisposition"]=json!("source-goal-unresolved");for key in ["actualLastNativeSourceGoalProofDigest","actualLastSourceProofFactReferences","actualLastSourceProofRoots","actualLastSourceGoalScalarAnswerAlternatives","actualCompetingPriorExactSourceGoalProofDigest","actualLastSourceGoalProofInventoryComplete","actualLastSourceGoalReferenceAssessmentComplete"]{r[key]=Value::Null;}r["actualPriorSourceProofNoLongerAvailable"]=json!(true);}
  if r["actualLastOrdinaryNativeAttributedGoalSource"].as_str().is_some_and(|root|removed.contains(root)){for key in ["actualLastOrdinaryNativeAttributedGoalSource","actualLastOrdinaryNativeAttributedGoalRevision","actualLastOrdinaryNativeAttributedGoalDisposition","actualLastOrdinaryNativeAttributedGoalAtom","actualLastOrdinaryNativeAttributedGoalProof"]{r[key]=Value::Null;}}
 }
 records.retain(|r|value_disjoint(r,removed));if records.is_empty(){return Value::Null;}
 let dropped=before["records"].as_array().map_or(0,Vec::len).saturating_sub(records.len());let rows=json!(records);
 json!({"schema":SCHEMA,"records":rows,"digest":hash(&rows),"actualSourceGoalEpisodesDeferredOrRetired":before["actualSourceGoalEpisodesDeferredOrRetired"].as_u64().unwrap_or(0).saturating_add(dropped as u64),"sameNativeGoalContextForElysiumAndOrdinaryDialogue":true,"externalEffectsAuthorized":false})
}
pub(super) fn field()->&'static str{FIELD}
