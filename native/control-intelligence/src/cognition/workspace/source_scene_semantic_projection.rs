//! Compact compositional abstraction of the shared native source scene.
//!
//! The original scene is a proof store, not a list of captions. Project its
//! distinct source participants, signed predicates and ordered connections
//! into an explanation graph before deciding what to say. Selection is over
//! exact source-bound claims, not repeated labels or a complete dump of the
//! source graph. The original source facts remain the authority for each
//! projection. Model roles and alternate worlds remain conditional.
use super::*;

const VERSION: &str = "asterion.control.native-source-semantic-projection/1";
fn stopped(c: &AtomicBool) -> Result<(), String> {
    if c.load(Ordering::Acquire) { Err("E_CANCELLED: native source semantic projection".into()) } else { Ok(()) }
}
fn normalized(v: &str) -> String { words(v).join(" ") }
fn safe(v: &str) -> bool {
    !v.trim().is_empty() && v.chars().count() <= 160 && !v.contains(['\n','\r']) && !pin(v)
}
fn pin(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn source_refs(v:&Value,roots:&BTreeSet<String>)->Vec<Value>{
    v.as_array().into_iter().flatten().filter(|r|{
        r["sourceRoot"].as_str().is_some_and(|p|roots.contains(p))&&
        (r["sourceFactId"].is_string()&&r["sourceFactDigest"].as_str().is_some_and(pin)||
         r["sourceByteSpan"].is_array()&&r["sourceByteSpanDigest"].as_str().is_some_and(pin))
    }).cloned().collect()
}
fn dedup(mut rows: Vec<Value>)->Vec<Value>{rows.sort_by_key(hash);rows.dedup();rows}
fn supports(v:&Value,roots:&BTreeSet<String>)->bool{let r=source_refs(v,roots);!r.is_empty()&&v.as_array().is_some_and(|s|s.len()==r.len())}
fn surface_name(v:&str)->String{v.replace('_'," ")}

#[derive(Clone,Default)]
struct NamedRole {
    exact_text: BTreeMap<String,Vec<Value>>,
    read_text: BTreeMap<String,Vec<Value>>,
    attached_text:BTreeMap<String,Attached>,
    candidates: BTreeMap<String,Name>,
    unknown_worlds:BTreeSet<String>,
}
#[derive(Clone,Default)]struct Attached{origins:BTreeSet<String>,relations:BTreeSet<String>,refs:Vec<Value>,composite:bool,projection_alias_of:BTreeSet<String>}
#[derive(Clone,Default)]
struct Name {
    worlds: BTreeSet<String>,
    candidate_ids:BTreeSet<String>,
    source_facts:Vec<Value>,
    qualified:bool,
    local:bool,
}
fn name_row(name:&str,n:&Name)->Value{json!({"conditionalSourceRolePhrase":name,"actualNativeRoleCandidateIds":n.candidate_ids,"actualCompatibleSourceInterpretationIds":n.worlds,"actualOriginalSourceFactReferences":n.source_facts,"actualSourceLocalizedRoleEvidence":n.local,"actualQualifiedPriorOrMeasuredRoleEvidence":n.qualified,"physicalClassIdentityEstablished":false})}
fn localized(o:&Value,phrase:&str)->bool{
    // These are current, original-crop comparison receipts already
    // validated on admission by source_native_compositional_scene_projection.
    let Some(b)=coord(o)else{return false};let Some(p)=o["scope"]["pin"].as_str()else{return false};
    o["sourceAttributes"].as_array().into_iter().flatten().any(|a|{
        a["actualNativeCompositionalCropRoleCandidates"].as_array().into_iter().flatten().any(|r|{
            r["conditionalSourceRolePhrase"].as_str().is_some_and(|v|normalized(v)==normalized(phrase))&&
            r["conditionalLocallyDistinguishedSourceRole"]==true&&r["actualOriginalSourceRasterSha256"]==p&&
            r["actualNormalizedSourceCropBox"]==json!(b)&&r["actualCurrentSourceQualifierContradictedByMemberPixels"]!=true&&
            r["actualIndependentFitAnalogueSupportCount"].as_u64().unwrap_or(0)>=2&&
            r["actualExactOriginalRoleCandidateReceiptSha256"].as_str().is_some_and(pin)
        })
    })
}
fn text_occurrence(o:&Value)->bool{
    let kind=o["observationKind"].as_str().unwrap_or("");
    kind.contains("glyph")||kind.contains("text")||kind.contains("label")||kind.contains("role-mention")||kind.contains("axis-tick")||kind.contains("legend")||kind.contains("heading")
}
fn name_index(scene:&Value,roots:&BTreeSet<String>,all_roots:&BTreeSet<String>,c:&AtomicBool)->Result<(BTreeMap<String,NamedRole>,BTreeSet<String>),String>{
    let mut names=BTreeMap::<String,NamedRole>::new();
    for (id,o) in scene["occurrences"].as_object().into_iter().flatten(){
        stopped(c)?;if !exact(o,roots)||!supports(&o["sourceFacts"],roots)||crate::cognition::workspace::visual_context_graph::source_identity_is_prose_content(o){continue;}
        let n=names.entry(id.clone()).or_default();
        for cue in o["sourceCues"].as_array().into_iter().flatten(){
            if !crate::cognition::workspace::visual_context_graph::source_identity_cue_can_name(o,cue)||!supports(&cue["sourceFacts"],roots){continue;}
            let Some(name)=cue["text"].as_str().filter(|v|safe(v))else{continue;};let authority=cue["authority"].as_str().unwrap_or("");
            // A text-bearing source is not an object-class classifier.
            if authority.contains("text")||authority.contains("glyph")||authority.contains("ocr"){
                let m=if authority=="exact-selected-serialized-source-text"||authority=="attributed-original-document-text"||authority=="original-document-text-geometry"{&mut n.exact_text}else{&mut n.read_text};
                m.entry(name.into()).or_default().extend(source_refs(&cue["sourceFacts"],roots));
            }
        }
    }
    let mut worlds=BTreeSet::<String>::new();let mut chosen=BTreeMap::<(String,String),BTreeSet<String>>::new();
    for w in scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten(){
        let Some(wid)=w["conditionalSceneInterpretationId"].as_str()else{continue;};worlds.insert(wid.into());
        for r in w["actualRoleAssignments"].as_array().into_iter().flatten(){
            let Some(id)=r["actualSourceOccurrenceId"].as_str()else{continue;};let Some(n)=names.get_mut(id)else{continue;};
            if let Some(cid)=r["conditionalChosenSourceRoleCandidateId"].as_str(){chosen.entry((id.into(),cid.into())).or_default().insert(wid.into());}else{n.unknown_worlds.insert(wid.into());}
        }
    }
    for q in scene["conceptCandidates"].as_array().into_iter().flatten(){stopped(c)?;
        let (Some(id),Some(cid),Some(phrase))=(q["occurrence"].as_str(),q["id"].as_str(),q["phrase"].as_str().filter(|v|safe(v)))else{continue;};
        let Some(n)=names.get_mut(id)else{continue;};let a=q["authority"].as_str().unwrap_or("");let contextual=a=="conditional-native-compositional-learned-original-source-role";let candidate_roots=if contextual{all_roots}else{roots};if !supports(&q["sourceFacts"],candidate_roots){continue;}
        if a=="conditional-native-original-source-lexical-glyph-reading"{let o=&scene["occurrences"][id];let valid=o["sourceAttributes"].as_array().into_iter().flatten().any(|r|r["actualOriginalGlyphOccurrence"]==id&&r["actualConditionalFullSourceLabel"]==phrase&&r["originalObjectiveVocabularyUsed"]==false&&r["actualPrintedTextIdentityEstablished"]==false&&r["actualPhysicalRoleOrClassEstablished"]==false&&r["actualOriginalGlyphWordReadings"].as_array().is_some_and(|x|!x.is_empty()&&x.iter().all(|w|w["actualCloseAlternativeSearchCompleted"]==true&&w["actualUniqueConditionalLexicalReading"]==true))&&r["actualOriginalGlyphSourceDigest"].as_str().is_some_and(|pin0|o["sourceAttributes"].as_array().into_iter().flatten().any(|a|{let e=&a["actualOriginalPixelGlyphSequenceEvidence"];e["schema"]=="asterion.control.owned-generic-source-glyph-sequence/1"&&hash(e)==pin0})));if valid{n.read_text.entry(phrase.into()).or_default().extend(source_refs(&q["sourceFacts"],roots));}continue;}
        if a=="conditional-native-learned-original-source-property-value"||a.contains("glyph")||a.contains("source-symbol-attachment-role")||a.contains("document-text")||a.contains("serialized-source-text"){continue;}
        let o=&scene["occurrences"][id];let local=localized(o,phrase);
        let mut compatible=chosen.get(&(id.to_owned(),cid.to_owned())).cloned().unwrap_or_default();if contextual{let factor=format!("source-acquired-contextual-role-conjunctive-world-qualification:{cid}");let verified=scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten().filter(|w|w["actualContributingFactors"].as_array().into_iter().flatten().any(|f|f["factorKind"]==factor&&f["heuristicEvidenceContribution"].as_f64().is_some_and(|x|x>0.0&&x<=0.50))).filter_map(|w|w["conditionalSceneInterpretationId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();n.unknown_worlds.extend(compatible.difference(&verified).cloned());compatible=compatible.intersection(&verified).cloned().collect();}
        let qualified=if contextual{!compatible.is_empty()}else{q["qualifiedPriorReference"].is_string()||a.contains("owner-attributed")||a.contains("learned-original-source-role")||a.contains("independent-measured-rule")};
        // Weak/unlocalized labels can remain alternatives when they were
        // actually selected in a source interpretation, but do not by
        // themselves create a foreground participant for a broad question.
        if !local&&!qualified&&compatible.is_empty(){continue;}
        let entry=n.candidates.entry(phrase.into()).or_default();entry.local|=local;entry.qualified|=qualified;entry.worlds.extend(compatible);entry.candidate_ids.insert(cid.into());entry.source_facts.extend(source_refs(&q["sourceFacts"],candidate_roots));
    }
    // Resolve *represented* role labels through original text-to-region
    // attachments, not class similarity. A glyph label may be provisional;
    // the unique projected attachment and its original text are retained as
    // separate evidence. Two target occurrences with the same label remain
    // distinct source participants.
    for (rid,r)in scene["relations"].as_object().into_iter().flatten(){if r["sourceRelation"]!="conditional original source text or symbol and projected region attachment"||!supports(&r["sourceFacts"],roots){continue;}let(Some(origin),Some(target))=(r["from"].as_str(),r["to"].as_str())else{continue;};if origin==target||scene["occurrences"][origin]["scope"]!=scene["occurrences"][target]["scope"]{continue;}
      for a in r["sourceAttributes"].as_array().into_iter().flatten().filter(|a|a["conditionalUniqueStructurallyCorroboratedProjectedTarget"]==true&&a["physicalReferenceEstablished"]==false){let Some(text)=a["conditionalOriginalSourceText"].as_str().filter(|v|safe(v))else{continue;};
       if !names.get(origin).is_some_and(|n|n.exact_text.keys().chain(n.read_text.keys()).any(|x|normalized(x)==normalized(text))){continue;}let Some(n)=names.get_mut(target)else{continue;};let e=n.attached_text.entry(text.into()).or_default();e.origins.insert(origin.into());e.relations.insert(rid.clone());e.refs.extend(source_refs(&r["sourceFacts"],roots));}
    }
    // A multi-line frame label is a single ordered source reading unit,
    // revalidated against every selected original glyph attachment. The
    // individual line texts remain readable source evidence, not competing
    // whole-frame labels.
    for (target,o) in scene["occurrences"].as_object().into_iter().flatten(){stopped(c)?;if !names.contains_key(target){continue;}
      for a in o["sourceAttributes"].as_array().into_iter().flatten(){if a["actualOriginalCompositeFrameLabelTarget"]!=target.as_str()||a["completeOriginalPrimaryReadingUnit"]!=true||a["physicalRoleIdentityEstablished"]!=false||!supports(&a["actualOriginalSourceFactReferences"],roots){continue;}let(Some(label),Some(parts),Some(order))=(a["actualConditionalCompositeOriginalSourceLabel"].as_str().filter(|s|safe(s)),a["actualOriginalOrderedGlyphAttachmentReadings"].as_array(),a["actualOriginalFrameReadingUnitOrder"].as_array())else{continue;};
       if parts.len()<2||parts.len()!=order.len()||!o["sourceAttributes"].as_array().into_iter().flatten().any(|v|v["actualOriginalPixelDiagramFramedRegion"]["actualSourceRegionLocalTextHierarchy"]["conditionalPrimaryReadingUnit"]==json!(order)){continue;}
       let mut evidence=Attached{composite:true,..Attached::default()};let mut texts=Vec::new();let mut valid=true;for part in parts{let(Some(origin),Some(text),Some(rid))=(part["actualOriginalGlyphSourceOccurrence"].as_str(),part["actualConditionalOriginalGlyphReading"].as_str(),part["actualOriginalUniqueProjectedAttachmentRelation"].as_str())else{valid=false;break;};let r=&scene["relations"][rid];if r["from"]!=origin||r["to"]!=target.as_str()||r["sourceRelation"]!="conditional original source text or symbol and projected region attachment"||!supports(&r["sourceFacts"],roots)||!supports(&part["actualOriginalSourceFactReferences"],roots)||!names.get(origin).is_some_and(|n|n.exact_text.keys().chain(n.read_text.keys()).any(|x|normalized(x)==normalized(text)))||!r["sourceAttributes"].as_array().into_iter().flatten().any(|w|w["conditionalOriginalSourceText"]==text&&w["conditionalUniqueStructurallyCorroboratedProjectedTarget"]==true&&w["actualMeasuredProjectedGeometry"]["actualExactOriginalFrameLocalGlyphAttachment"].is_object()){valid=false;break;}
        evidence.origins.insert(origin.into());evidence.relations.insert(rid.into());evidence.refs.extend(source_refs(&r["sourceFacts"],roots));texts.push(text.trim());}
       if !valid||normalized(&texts.join(" "))!=normalized(label){continue;}evidence.refs.extend(source_refs(&a["actualOriginalSourceFactReferences"],roots));if let Some(n)=names.get_mut(target){n.attached_text.insert(label.into(),evidence);}
      }
    }
    // Same exact raster projection can be observed through independent
    // component/frame adapters. Expose a corroborated represented label
    // at its identical coordinate alias with explicit original target
    // witness. This is projection equivalence, not physical identity.
    let mut groups=BTreeMap::<String,Vec<String>>::new();for id in names.keys(){let o=&scene["occurrences"][id];if text_occurrence(o)||o["scope"]["kind"]!="raster"||coord(o).is_none(){continue;}groups.entry(hash(&json!([o["scope"],o["normalizedBounds"]]))).or_default().push(id.clone());}
    for group in groups.values().filter(|g|g.len()>1){stopped(c)?;let frame_labels=group.iter().filter(|id|scene["occurrences"][*id]["sourceAttributes"].as_array().into_iter().flatten().any(|a|a["actualOriginalPixelDiagramFramedRegion"].is_object())).flat_map(|id|names[id].attached_text.iter().map(move |(t,e)|(id.clone(),t.clone(),e.clone()))).collect::<Vec<_>>();
      if frame_labels.is_empty(){continue;}let meanings=frame_labels.iter().filter(|(_,_,e)|e.composite).map(|(_,t,_)|normalized(t)).collect::<BTreeSet<_>>();let candidates=if meanings.is_empty(){frame_labels.iter().map(|(_,t,_)|normalized(t)).collect::<BTreeSet<_>>()}else{meanings};if candidates.len()!=1{continue;}
      for id in group{let Some(n)=names.get_mut(id)else{continue;};if !n.attached_text.is_empty(){continue;}for (canonical,text,e) in &frame_labels{if !candidates.contains(&normalized(text))||id==canonical{continue;}let mut witness=e.clone();witness.projection_alias_of.insert(canonical.clone());witness.refs.extend(source_refs(&scene["occurrences"][id]["sourceFacts"],roots));n.attached_text.insert(text.clone(),witness);}}
    }
    for n in names.values_mut(){for v in n.exact_text.values_mut().chain(n.read_text.values_mut()){*v=dedup(std::mem::take(v));}for v in n.candidates.values_mut(){v.source_facts=dedup(std::mem::take(&mut v.source_facts));}for v in n.attached_text.values_mut(){v.refs=dedup(std::mem::take(&mut v.refs));}}
    Ok((names,worlds))
}
fn member_colour(o:&Value)->Option<(String,Value)>{
    let b=coord(o)?;let pin0=o["scope"]["pin"].as_str()?;
    for a in o["sourceAttributes"].as_array().into_iter().flatten(){let m=&a["actualOriginalMembershipAppearanceAndShapeWitness"];
        if m["schema"]!="asterion.control.source-mask-member-appearance/1"||m["actualOriginalSourceRasterSha256"]!=pin0||m["actualOriginalSourceNormalizedRegion"]!=json!(b)||m["actualDerivedOverviewNotOriginalMembership"]!=false||m["actualExactOriginalMembershipNotConfirmedPhysicalObject"]!=true{continue;}
        let counts=&m["actualFitHeldMemberNonmemberSampleCounts"];
        if counts[0].as_u64().unwrap_or(0)<8||counts[2].as_u64().unwrap_or(0)<8{continue;}
        let a=&m["actualFitMemberColorDistribution"][0];let z=&m["actualHeldMemberColorDistribution"][0];
        let Some(name)=a["actualBasicPerceptualColorFamily"].as_str().filter(|v|safe(v))else{continue;};
        let (Some(x),Some(y))=(a["actualSampleFraction"].as_f64(),z["actualSampleFraction"].as_f64())else{continue;};
        if z["actualBasicPerceptualColorFamily"]!=name||x<=0.5||y<=0.5{continue;}
        return Some((name.into(),json!({"actualOriginalProjectionColourName":name,"actualOriginalFitMemberColourWitness":a,"actualOriginalHeldMemberColourWitness":z,"actualOriginalMembershipMaskSha256":m["actualSourceMembershipObserver"]["actualSourceMembershipMaskSha256"],"actualFitSourceMembershipAndRgbSampleSha256":m["actualFitSourceMembershipAndRgbSampleSha256"],"actualHeldSourceMembershipAndRgbSampleSha256":m["actualHeldSourceMembershipAndRgbSampleSha256"],"actualOriginalSourceFactReferences":o["sourceFacts"],"physicalMaterialEstablished":false})));}
    None
}
fn rectangular_colour(o:&Value)->Option<(String,Value)>{let b=coord(o)?;let pin0=o["scope"]["pin"].as_str()?;
 for a in o["sourceAttributes"].as_array().into_iter().flatten(){let w=&a["actualOriginalRectangularSourceAppearanceWitness"];let pixels=&w["actualOriginalRectangularSourceAppearance"];
  if w["actualOriginalSourceRasterSha256"]!=pin0||w["actualOriginalNormalizedSourceCropBox"]!=json!(b)||pixels["letterboxOrResizedSourcePaddingExcluded"]!=true||pixels["actualOriginalSamplePixelCount"].as_u64().unwrap_or(0)<16{continue;}
  let first=&pixels["actualOriginalSourceConditionalBasicColorDistribution"][0];let Some(colour)=first["conditionalBasicPerceptualColorFamily"].as_str().filter(|v|safe(v))else{continue;};if first["actualOriginalSamplePixelFraction"].as_f64().unwrap_or(0.)<0.6{continue;}
  return Some((colour.into(),json!({"actualOriginalSourceRectangleAppearanceDigest":hash(w),"actualOriginalSourceColourDistributionLeadingWitness":first,"actualOriginalSourceFactReferences":o["sourceFacts"],"sampledRectangleNotPhysicalObjectMask":true})));}
 None}
fn source_position(o:&Value)->String{
    for a in o["sourceAttributes"].as_array().into_iter().flatten(){let f=&a["actualNativeSourceProjectedEventFrame"];if f["schema"]=="asterion.control.native-original-source-projected-event-frame/1"&&f["actualNativeSourceProjectedEventOccurrenceId"]==o["id"]&&f["conditionalProjectedRelationNotPhysicalActionOrCausalFact"]==true{if let Some(pred)=f["actualOriginalSourceProjectedEventPredicate"].as_str().filter(|v|safe(v)){let label=surface_name(pred.trim_start_matches("source_projected_"));return format!("original projected event ‘{label}’ in source interval {}",f["actualOriginalSourceEventOrdinalInterval"]);}}}
    if let Some(b)=coord(o){let x=(b[0]+b[2])*0.5;let y=(b[1]+b[3])*0.5;
        let vertical=if y<1./3.{"upper"}else if y>2./3.{"lower"}else{"middle"};let horizontal=if x<1./3.{"left"}else if x>2./3.{"right"}else{"centre"};
        if (b[2]-b[0])*(b[3]-b[1])>=0.88{return "whole-frame source region".into();}
        return format!("{vertical}-{horizontal} region");}
    if let (Some(a),Some(b))=(o["sourceInterval"]["start"].as_i64(),o["sourceInterval"]["end"].as_i64()){
        let unit=o["scope"]["units"].as_str().unwrap_or("source ticks");if unit=="presentation-us"{return format!("{:.2}–{:.2} s source interval",a as f64/1e6,b as f64/1e6);}return format!("source interval {a}–{b} ({unit})");}
    "original source region".into()
}
fn names_for<'a>(n:&'a NamedRole,worlds:&BTreeSet<String>)->(Vec<&'a str>,bool){
    let selected=n.candidates.iter().filter(|(_,r)|!r.worlds.is_disjoint(worlds)).map(|(v,_)|v.as_str()).collect::<Vec<_>>();
    if !selected.is_empty(){let exhaustive=!worlds.is_empty()&&worlds.iter().all(|w|n.candidates.values().any(|r|r.worlds.contains(w)))&&n.unknown_worlds.is_disjoint(worlds);return(selected,exhaustive);}
    (n.candidates.iter().filter(|(_,r)|r.local||r.qualified).map(|(v,_)|v.as_str()).collect(),false)
}
fn reference(scene:&Value,names:&BTreeMap<String,NamedRole>,id:&str,worlds:&BTreeSet<String>)->String{
    let o=&scene["occurrences"][id];let pos=source_position(o);let Some(n)=names.get(id)else{return pos;};
    if n.exact_text.len()==1{return format!("‘{}’",n.exact_text.keys().next().unwrap());}
    if !n.attached_text.is_empty(){let composite=n.attached_text.iter().filter(|(_,a)|a.composite).map(|(text,_)|text.as_str()).collect::<Vec<_>>();let labels=if composite.is_empty(){n.attached_text.keys().take(3).map(String::as_str).collect::<Vec<_>>()}else{composite};return format!("the {} represented by source label ‘{}’",pos,labels.join("’ / ‘"));}
    let (selected,complete)=names_for(n,worlds);
    if selected.len()==1&&complete{return format!("the {} interpreted as ‘{}’",pos,selected[0]);}
    if !selected.is_empty(){return format!("the {} (possibly ‘{}’{})",pos,selected.iter().take(3).copied().collect::<Vec<_>>().join("’ or ‘"),if selected.len()>3{" or another retained role"}else{""});}
    if !n.exact_text.is_empty(){return format!("the {} with labels ‘{}’",pos,n.exact_text.keys().take(3).map(String::as_str).collect::<Vec<_>>().join("’ / ‘"));}
    if !n.read_text.is_empty(){return format!("the {} read provisionally as ‘{}’",pos,n.read_text.keys().take(3).map(String::as_str).collect::<Vec<_>>().join("’ / ‘"));}
    if let Some((colour,_))=member_colour(o){return format!("the {colour} {pos}");}format!("the {pos}")
}

#[derive(Clone)]
struct Claim{
    class:&'static str, atom:Value, role_ids:BTreeSet<String>, relations:BTreeSet<String>,
    worlds:BTreeSet<String>, refs:Vec<Value>, original:Vec<Value>, counter:bool, strength:u8,
}
impl Claim{
    fn key(&self)->String{hash(&json!([self.class,self.atom]))}
    fn predicate(&self)->&str{self.atom["predicate"].as_str().unwrap_or("")}
    fn opposite_key(&self)->String{let mut a=self.atom.clone();let neg=a["negative"]==true;a["negative"]=json!(!neg);hash(&json!([self.class,a]))}
    fn receipt(&self)->Value{json!({"actualSemanticClaimProjectionId":self.key(),"actualSourceGroundedNativeAtom":self.atom,"actualOriginalSourceOccurrenceIds":self.role_ids,"actualOriginalSourceRelationIds":self.relations,"actualCompatibleSourceInterpretationIds":self.worlds,"actualOriginalSourceFactReferences":self.refs,"actualOriginalClaimWitnessLocations":self.original,"actualCompetingOrOpposingSourceEvidence":self.counter,"sourceClaimEpistemicKind":self.class,"physicalIdentityCausationOrOperationalFactEstablished":false})}
}
fn add(all:&mut BTreeMap<String,Claim>,mut q:Claim){
    if q.refs.is_empty()||q.role_ids.is_empty(){return;}
    let key=q.key();if let Some(row)=all.get_mut(&key){row.worlds.extend(q.worlds);row.role_ids.extend(q.role_ids);row.relations.extend(q.relations);row.refs.append(&mut q.refs);row.original.append(&mut q.original);row.counter|=q.counter;row.strength=row.strength.max(q.strength);}else{all.insert(key,q);}
}
fn atom(pred:&str,args:Vec<Value>,negative:bool)->Value{json!({"predicate":pred,"arguments":args,"negative":negative})}
fn ids_from(v:&Value,scene:&Value,roots:&BTreeSet<String>,out:&mut BTreeSet<String>){match v{Value::String(s)=>{if exact(&scene["occurrences"][s],roots){out.insert(s.clone());}},Value::Array(a)=>for x in a{ids_from(x,scene,roots,out);},Value::Object(o)=>for x in o.values(){ids_from(x,scene,roots,out);},_=>{}}}
fn relations_valid(rels:&BTreeSet<String>,scene:&Value,roots:&BTreeSet<String>)->bool{rels.iter().all(|id|supports(&scene["relations"][id]["sourceFacts"],roots))}
fn world_dependency(scene:&Value,w:&Value,h:&Value)->bool{
 let selected=w["actualConditionalMeaningAssignments"].as_array().into_iter().flatten().filter_map(|x|x["conditionalChosenSemanticHypothesisId"].as_str()).collect::<BTreeSet<_>>();
 let Some(start)=h["id"].as_str()else{return false;};let mut agenda=vec![start];let mut visited=BTreeSet::new();
 while let Some(id)=agenda.pop(){if !visited.insert(id){continue;}let Some(q)=scene["semanticHypotheses"].as_array().into_iter().flatten().find(|x|x["id"]==id)else{return false;};
    if !q["conditionalReferenceRelations"].as_array().into_iter().flatten().all(|rid|w["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten().any(|x|x["actualSourceRelationId"]==*rid&&x["conditionalSharedSourceRecurrenceSelected"]==true))||!q["modelSourceEvidenceRelations"].as_array().into_iter().flatten().all(|rid|w["actualConditionalCrossModalAssignments"].as_array().into_iter().flatten().any(|x|x["actualSourceRelationId"]==*rid&&x["conditionalSourceAssociationSelected"]==true)){return false;}
    for rid in q["modelSourceEvidenceRelations"].as_array().into_iter().flatten().filter_map(Value::as_str){for r in scene["relations"][rid]["sourceAttributes"].as_array().into_iter().flatten(){
     if r["conditionalQualifiedCurrentSourceModelRelationEvidence"]!=true||r["actualIndependentNativeVisualRelationalCompositionModelId"]!=q["priorTransferId"]||r["actualConditionalConclusionRoleOccurrences"]!=q["subjects"]||r["conditionalComposedSourceRelationPredicate"]!=q["predicate"]||r["conditionalComposedSourceRelationNegativePolarity"]!=q["negative"]||r["actualConditionalComposedSemanticHypothesisId"].as_str().is_some_and(|x|x!=id){continue;}
     for p in r["actualCurrentSourcePremiseHypothesisIds"].as_array().into_iter().flatten().filter_map(Value::as_str){if p==id||!selected.contains(p){return false;}agenda.push(p);}
    }}
 }true
}

fn role_quality(n:&NamedRole)->u8{
    if n.candidates.values().any(|x|x.qualified||x.local){4}else if !n.exact_text.is_empty()||!n.attached_text.is_empty(){3}else if !n.candidates.is_empty(){2}else if !n.read_text.is_empty(){1}else{0}
}
fn directional(r:&Value)->bool{
    let k=r["sourceRelation"].as_str().unwrap_or("");!k.contains("undirected")&&(k.contains("directed-source")||k.contains("directed-connection")||k=="observed_arrow_shape_connection_hypothesis_not_causality"||r["sourceAttributes"].as_array().into_iter().flatten().any(|a|a["actualOriginalDirectedSourceConnection"]==true||a["actualSourceArrowDirectionEstablished"]==true||a["actualOriginalSourceDirectionWitness"].is_object()||matches!(a["conditionalEffectiveSourceDirection"].as_str(),Some("first"|"second"))))
}
fn measured_predicate(scene:&Value,r:&Value)->Option<&'static str>{
 if !matches!(r["status"].as_str(),Some("measured"|"attributed")){
  if r["relation"]!="sourceConnection"{return None;}
  let (Some(a),Some(b))=(r["from"].as_str(),r["to"].as_str())else{return None;};let first=&scene["occurrences"][a];let second=&scene["occurrences"][b];
  let is_raw=r["sourceAttributes"].as_array().into_iter().flatten().any(|w|w["actualOriginalSourceConnectorWitness"].is_object());
  if is_raw{let direction=crate::cognition::workspace::visual_context_graph::original_connector_direction(r,first,second)?;return Some(if direction{"directed_source_connection"}else{"source_connection"});}
  if !directional(r){return None;}
 }match r["relation"].as_str()?{
    "sourceConnection"=>Some(if directional(r){"directed_source_connection"}else{"source_connection"}),
    "sourcePart"=>Some("depicted_part_relation"),"contains"=>Some("projected_contains"),
    "leftOf"=>Some("projected_left_of"),"above"=>Some("projected_above"),"overlaps"=>Some("projected_overlaps"),"earlierThan"=>Some("source_earlier_than"),_=>None}}
fn relation_claims(scene:&Value,names:&BTreeMap<String,NamedRole>,roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,focus:&BTreeSet<String>,c:&AtomicBool)->Result<(),String>{
    // For broad scenes a dense measured positional graph can contain many
    // redundant pairs. Keep the nearest exact counterpart for each source
    // role and positional family, not every unrelated pair of boxes.
    let mut neighbors=BTreeMap::<(String,&str),(&str,f64)>::new();
    for(id,r)in scene["relations"].as_object().into_iter().flatten(){let Some(pred)=measured_predicate(scene,r)else{continue;};if matches!(pred,"directed_source_connection"|"source_connection"|"depicted_part_relation"|"source_earlier_than"){continue;}
        let(Some(a),Some(b))=(r["from"].as_str(),r["to"].as_str())else{continue;};if same_source_projection(&scene["occurrences"][a],&scene["occurrences"][b]){continue;}let(Some(na),Some(nb))=(names.get(a),names.get(b))else{continue;};if role_quality(na)==0||role_quality(nb)==0{continue;}
        let(Some(x),Some(y))=(coord(&scene["occurrences"][a]),coord(&scene["occurrences"][b]))else{continue;};let cost=((x[0]+x[2]-y[0]-y[2])*0.5).hypot((x[1]+x[3]-y[1]-y[3])*0.5);
        for k in [a,b]{let entry=neighbors.entry((k.into(),pred)).or_insert((id,cost));if cost<entry.1{*entry=(id,cost);}}
    }
    let nearest=neighbors.values().map(|(id,_)|*id).collect::<BTreeSet<_>>();
    for (id,r) in scene["relations"].as_object().into_iter().flatten(){stopped(c)?;let Some(pred)=measured_predicate(scene,r)else{continue;};
        let(Some(a),Some(b))=(r["from"].as_str(),r["to"].as_str())else{continue;};if a==b||!names.contains_key(a)||!names.contains_key(b)||!supports(&r["sourceFacts"],roots){continue;}
        let(x,y)=(&scene["occurrences"][a],&scene["occurrences"][b]);if x["scope"]!=y["scope"]{continue;}
        let qa=role_quality(&names[a]);let qb=role_quality(&names[b]);let named=qa>0&&qb>0;let focus=focus.contains(a)||focus.contains(b);
        // Positional measurements are contextual claims, not a scene ontology.
        // Do not let all pairwise box relations overwhelm actual interaction.
        if !named&&!focus&&!matches!(pred,"directed_source_connection"|"source_connection"|"depicted_part_relation"){continue;}
        if !focus&&!nearest.contains(id.as_str())&&!matches!(pred,"directed_source_connection"|"source_connection"|"depicted_part_relation"|"source_earlier_than"){continue;}
        if text_occurrence(x)&&text_occurrence(y)&&!focus&&!matches!(pred,"directed_source_connection"|"source_connection"){continue;}
        let strength=match pred{"directed_source_connection"=>7,"source_connection"|"depicted_part_relation"=>5,"source_earlier_than"=>4,_=>if named{3}else{2}};
        add(all,Claim{class:if r["status"]=="conditional"{"conditional-source-structure"}else{"measured-source-relation"},atom:atom(pred,vec![json!(a),json!(b)],false),role_ids:BTreeSet::from([a.into(),b.into()]),relations:BTreeSet::from([id.clone()]),worlds:BTreeSet::new(),refs:source_refs(&r["sourceFacts"],roots),original:vec![json!({"actualOriginalSourceRelationId":id,"actualOriginalRelationKind":r["sourceRelation"],"actualOriginalRelationDigest":hash(r),"actualOriginalSourceCoordinateScope":x["scope"]})],counter:false,strength});
    }Ok(())
}
/// Independent observer meanings belong in the ordinary explanation graph,
/// not an opt-in static-image/recording caption. All source operand and
/// original edge witnesses retain their original scope-specific authority.
fn observed_role_context_claims(scene:&Value,names:&BTreeMap<String,NamedRole>,roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,focus:&BTreeSet<String>,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let mut work=grant["work"].as_u64().unwrap_or(10000)/15;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/35;let mut resident=0u64;
 let mut rows=scene["occurrences"].as_object().into_iter().flatten().filter(|(id,_)|names.contains_key(*id)).collect::<Vec<_>>();rows.sort_by_key(|(id,_)|std::cmp::Reverse((focus.contains(*id),role_quality(&names[*id]))));
 for(id,o)in rows{stopped(c)?;if work==0{return Ok(());}work-=1;let Some(r)=o["sourceAttributes"].as_array().into_iter().flatten().filter_map(|a|a.get("actualNativeObservedOriginalSourceRoleContext")).find(|r|r["schema"]=="asterion.control.native-observed-relational-role-context/1"&&r["actualOriginalSourceOccurrenceId"]==*id&&r["actualOriginalSourceScope"]==o["scope"]&&r["actualObservedContextNotPhysicalIdentityClassActionOrCause"]==true)else{continue};
  for m in r["actualOriginalSourceRoleContextMotifs"].as_array().into_iter().flatten(){let predicates=m["actualSourceRelativeRolePathPredicates"].as_array().map(Vec::as_slice).unwrap_or(&[]);if predicates.len()!=2||predicates.iter().any(|p|p.as_str().is_none_or(|v|!safe(v))){continue;}let mut paths=Vec::new();for w in m["actualOriginalQualifiedRoleContextPathWitnesses"].as_array().into_iter().flatten(){if work==0{return Ok(());}work-=1;let ids=&w["actualOriginalRoleContextParticipantOccurrences"];let role_ids=strings(ids);let relations=strings(&w["actualOriginalSourceRoleContextRelationIds"]);if ids.as_array().is_none_or(|v|v.len()!=3||v[0]!=*id)||role_ids.len()!=3||role_ids.iter().any(|v|!names.contains_key(v)||scene["occurrences"][v]["scope"]!=o["scope"])||!relations_valid(&relations,scene,roots)||relations.len()<2||!supports(&w["actualOriginalSourceFactReferences"],roots)||w["actualSourceRelativeRolePathPredicates"]!=json!(predicates){continue;}let named=role_ids.iter().filter(|v|role_quality(&names[*v])>0).count();paths.push((usize::from(!focus.is_disjoint(&role_ids)),named,role_ids,relations,w));}
   // One best independently grounded path per observed relative predicate
   // pattern makes the represented functional/structural role legible
   // without claiming all same-pattern neighbors are the same object.
   paths.sort_by_key(|v|std::cmp::Reverse((v.0,v.1)));let Some((_,named,role_ids,relations,w))=paths.into_iter().next()else{continue};let proof=json!({"actualOriginalSourceRoleContextReceiptDigest":hash(r),"actualExactObservedRoleContextPathWitness":w,"actualOtherObservedSamePatternSourcePathCount":m["actualObservedSourceRoleMotifOccurrenceCount"],"actualObservedContextNotPhysicalIdentityClassOrCause":true});let cost=crate::cognition::engineering::resident_bytes(&proof)?.saturating_mul(2);if resident.saturating_add(cost)>memory{continue;}resident+=cost;
   add(all,Claim{class:"source-observed-relational-role-path",atom:atom("source_observed_relational_role_path",vec![json!(id),json!(predicates),w["actualOriginalRoleContextParticipantOccurrences"].clone()],false),role_ids,relations,worlds:BTreeSet::new(),refs:source_refs(&w["actualOriginalSourceFactReferences"],roots),original:vec![proof],counter:false,strength:if named>=2{9}else{7}});
  }
 }
 Ok(())
}
fn observer_relation_claims(scene:&Value,names:&BTreeMap<String,NamedRole>,roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,c:&AtomicBool)->Result<(),String>{
 use crate::cognition::workspace::visual_context_graph::source_observation_relation_semantics as semantics;
 for (id,r) in scene["relations"].as_object().into_iter().flatten(){stopped(c)?;if r["status"]!="conditional"||!supports(&r["sourceFacts"],roots){continue;}
  let(Some(a),Some(b),Some(kind))=(r["from"].as_str(),r["to"].as_str(),r["sourceRelation"].as_str())else{continue};if a==b||!names.contains_key(a)||!names.contains_key(b){continue;}
  let x=&scene["occurrences"][a];let y=&scene["occurrences"][b];if x["sourceRoot"]!=y["sourceRoot"]{continue;}
  let(Some(na),Some(nb))=(x["sourceNode"].as_str(),y["sourceNode"].as_str())else{continue};
  let xa=x["sourceAttributes"].as_array().map(Vec::as_slice).unwrap_or(&[]);let ya=y["sourceAttributes"].as_array().map(Vec::as_slice).unwrap_or(&[]);let ra=r["sourceAttributes"].as_array().map(Vec::as_slice).unwrap_or(&[]);let Some(m)=semantics::qualify(kind,ra,xa,ya,na,nb).or_else(||semantics::qualify_recording(kind,ra,xa.iter().filter_map(|v|v.get("actualOriginalGraphProjectionGeometry")).find(|g|g.get("actualConditionalNativeOriginalRoleSampleProjection").is_some())?,ya.iter().filter_map(|v|v.get("actualOriginalGraphProjectionGeometry")).find(|g|g.get("actualConditionalNativeOriginalRoleSampleProjection").is_some())?,x["sourceRoot"].as_str()?,na,nb))else{continue};if (x["scope"]!=y["scope"])!=m.cross_scope{continue;}
  let mut worlds=BTreeSet::new();if matches!(kind,"conditional_direct_original_structure_role_recurrence"|"source-conditional-native-adjacent-original-track-role-recurrence"){for world in scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten(){if world["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten().any(|v|v["actualSourceRelationId"]==*id&&v["conditionalSharedSourceRecurrenceSelected"]==true){if let Some(w)=world["conditionalSceneInterpretationId"].as_str(){worlds.insert(w.to_owned());}}}if worlds.is_empty(){continue;}}
  let(left,right)=if m.symmetric&&!m.cross_scope&&a>b{(b,a)}else{(a,b)};
  add(all,Claim{class:"native-observer-relative-source-relation",atom:atom(m.predicate,vec![json!(left),json!(right)],false),role_ids:BTreeSet::from([a.into(),b.into()]),relations:BTreeSet::from([id.clone()]),worlds,refs:source_refs(&r["sourceFacts"],roots),original:vec![json!({"actualOriginalSourceRelationId":id,"actualOriginalObserverRelativeRelationKind":kind,"actualOriginalRelationDigest":hash(r),"actualOriginalObserverRelativeStateFamily":m.state_family,"actualOriginalProjectedScopeOnly":true})],counter:false,strength:if matches!(m.predicate,"source_visible_foreground_of"|"source_visible_contour_continuation"|"source_visible_membership_bridge"|"source_original_structure_persistence_without_unique_identity"){8}else{6}});
 }
 Ok(())
}
fn comparison_states(v:&Value)->Vec<String>{v["actualAdmittedSourceStateAlternatives"].as_array().into_iter().flatten().filter_map(|x|x["actualConditionalSourceState"].as_str()).filter(|v|safe(v)).map(str::to_owned).collect::<BTreeSet<_>>().into_iter().collect()}
fn state_relation_ids(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();for state in v["actualAdmittedSourceStateAlternatives"].as_array().into_iter().flatten(){let w=&state["actualOriginalSourceStateWitness"];if let Some(id)=w["actualOriginalSourceRelationId"].as_str(){out.insert(id.to_owned());}out.extend(w["actualOriginalSourceRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}out}
fn trajectory_claims(scene:&Value,names:&BTreeMap<String,NamedRole>,roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let trajectory=&scene["actualSourceConditionedHigherOrderReasoning"]["actualNativeOriginalSourceMultiviewStateTrajectory"];let mut work=grant["work"].as_u64().unwrap_or(10000)/12;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/30;let mut resident=0u64;
 for world in trajectory["actualConditionalMultiviewSourceStateTrajectoryWorlds"].as_array().into_iter().flatten(){let Some(wid)=world["actualConditionalSceneInterpretationId"].as_str()else{continue};let worlds=BTreeSet::from([wid.to_owned()]);let comparisons=world["actualNativeMultiviewSourceStateComparisons"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  // Keep the entire linked visibility interval as one goal-selectable
  // source semantic claim. Do not lose a disappearance/reobservation,
  // model contradiction, or possible cover in the generic object captions.
  for row in world["actualNativeOriginalRoleMotionAndVisibilityTransitions"].as_array().into_iter().flatten(){stopped(c)?;if work==0{return Ok(());}work-=1;
   if row["actualConditionalSceneInterpretationId"]!=wid||row["actualUnobservedSourceRoleVisibilityOrPhysicalMotionCauseNotEstablished"]!=true||!supports(&row["actualOriginalSourceFactReferences"],roots){continue;}
   let before=strings(&row["actualEarlierOriginalRoleObservationIds"]);let after=strings(&row["actualLaterOriginalRoleObservationIds"]);if before.is_empty()||after.is_empty()||!before.is_disjoint(&after)||before.iter().chain(&after).any(|x|!names.contains_key(x)){continue;}
   let (Some(a),Some(b))=(row["actualEarlierAndLaterOriginalSourceOrdinals"][0].as_u64(),row["actualEarlierAndLaterOriginalSourceOrdinals"][1].as_u64())else{continue};if a>=b{continue;}
   let mut relations=strings(&row["actualOriginalRoleRecurrenceRelationIds"]);if relations.is_empty()||!relations_valid(&relations,scene,roots){continue;}
   let mut roles=before.union(&after).cloned().collect::<BTreeSet<_>>();let mut covers=Vec::new();
   for cover in row["actualConditionalPossibleProjectedForegroundObstructionAlternatives"].as_array().into_iter().flatten(){let(Some(fg),Some(rid),Some(ord))=(cover["actualOriginalSourceForegroundOccurrenceId"].as_str(),cover["actualIndependentOriginalVisibleLayerRoleRelationId"].as_str(),cover["actualOriginalInterveningSourceOrdinal"].as_u64())else{continue;};
    if a>=ord||ord>=b||roles.contains(fg)&&before.contains(fg)||after.contains(fg)||!names.contains_key(fg)||cover["actualDistinctOriginalForegroundNotCandidateTrajectoryMember"]!=true||cover["actualProjectedBoxIntersectionNotVerifiedForegroundMaskCoverageOrPhysicalOcclusion"]!=true||!supports(&cover["actualOriginalSourceFactReferences"],roots)||!scene["relations"][rid].is_object(){continue;}
    roles.insert(fg.into());relations.insert(rid.into());covers.push(json!([fg,ord,cover["actualProjectedEnvelopeFullyContainedInForegroundBox"]]));
   }
   if !relations_valid(&relations,scene,roots){continue;}
   let gaps=row["actualInterveningSampleObserverInventory"].as_array().into_iter().flatten().filter(|x|x["actualSourceRoleObserverAlternatives"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|w|w["actualExactAdmittedCurrentOriginalTrackProjectionAvailable"]!=true))).filter_map(|x|x["actualOriginalSourceSampleOrdinal"].as_u64()).collect::<BTreeSet<_>>();
   let alternatives=row["actualConditionalCompetingProjectedTrajectoryAlternatives"].as_array().into_iter().flatten().filter(|m|m["conditionalHeldEarlierObservedRoleInsideProjectedModelGuard"]==true&&m["actualHeldEarlierSampleNotUsedInFit"]==true&&m["actualLaterOriginalSampleNotUsedInFitOrEarlierQualification"]==true).filter_map(|m|Some(json!([m["conditionalProjectedMotionHypothesis"].as_str()?,m["conditionalObservedLaterRoleCompatibleWithEarlierMotionHypothesis"].as_bool()?]))).collect::<Vec<_>>();
   let args=vec![json!(before),json!(after),json!([a,b]),json!(gaps),json!(covers),json!(alternatives),json!([row["actualGuardedProjectedCenterChangeSupported"],row["actualRegisteredRoleDisplacementBeyondAllRetainedDistributedSourceRegistrationAlternatives"],row["actualRoleDisplacementCompatibleWithSomeRetainedDistributedSourceRegistration"],row["actualInterveningSourceObserverInventoryCompleteWithinGrant"],row["actualOriginalSampleGapOrUnresolvedRoleObservation"]])];
   let original=json!({"actualOriginalMotionVisibilityReceiptDigest":hash(row),"actualOriginalConditionalSourceRoleTrajectoryComponentId":row["actualConditionalSourceRoleTrajectoryComponentId"],"actualConditionalSceneInterpretationId":wid,"actualConditionalTrajectoryNotPhysicalIdentityOrCause":true});
   let cost=crate::cognition::engineering::resident_bytes(&json!(args))?.saturating_add(crate::cognition::engineering::resident_bytes(&original)?).saturating_mul(2);if resident.saturating_add(cost)>memory{continue;}resident+=cost;
   add(all,Claim{class:"source-linked-role-motion-visibility",atom:atom("source_linked_role_visibility_trajectory",args,false),role_ids:roles,relations,worlds:worlds.clone(),refs:source_refs(&row["actualOriginalSourceFactReferences"],roots),original:vec![original],counter:false,strength:11});
  }
  for row in world["actualConditionalOriginalHierarchyContextRecurrenceCandidates"].as_array().into_iter().flatten(){stopped(c)?;if work==0{return Ok(());}work-=1;if row["actualConditionalSceneInterpretationId"]!=wid||!supports(&row["actualOriginalSourceFactReferences"],roots){continue;}
   let Some(predicate)=row["actualOriginalHierarchyMembershipPredicate"].as_str().filter(|p|safe(p))else{continue;};let parents=row["actualOriginalFirstAndSecondCanonicalContextOccurrences"].as_array().map(Vec::as_slice).unwrap_or(&[]);if parents.len()!=2{continue;}
   let members=row["actualIndependentRecurringChildRoleEvidence"].as_array().into_iter().flatten().filter_map(|r|r["actualFirstAndSecondOriginalMemberOccurrenceIds"].as_array().filter(|v|v.len()==2)).cloned().collect::<Vec<_>>();if members.len()<2{continue;}
   let roles=parents.iter().chain(members.iter().flatten()).filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let relations=strings(&row["actualOriginalSourceRelationIds"]);if roles.len()<6||roles.iter().any(|id|!names.contains_key(id))||!relations_valid(&relations,scene,roots){continue;}
   let unique=row["conditionalUniqueStructuralContextAnalogueWithinAdmittedDepictions"]==true&&row["actualContextAlternativeInventoryCompleteWithinGrant"]==true;let opposition=row["actualCurrentRoleCorrespondenceOpposesContextReuse"]==true;
   let args=vec![json!(predicate),json!(parents),json!(members)];let original=json!({"actualConditionalUniqueStructuralContextAnalogue":unique,"actualCurrentRoleCorrespondenceOpposesContextReuse":opposition,"actualOriginalHierarchyContextCorrespondenceId":row["actualOriginalHierarchyContextCorrespondenceId"],"actualExactOriginalHierarchyContextCorrespondenceReceiptDigest":hash(row),"actualConditionalSceneInterpretationId":wid,"actualAlternativeContextOccurrences":[row["actualFirstSameDepictionCompetingContextOccurrences"].clone(),row["actualSecondSameDepictionCompetingContextOccurrences"].clone()],"actualStructuralAnalogyNotPhysicalIdentityEstablished":true});
   let cost=crate::cognition::engineering::resident_bytes(&json!(args))?.saturating_add(crate::cognition::engineering::resident_bytes(&original)?).saturating_mul(2);if resident.saturating_add(cost)>memory{continue;}resident+=cost;
   add(all,Claim{class:"source-hierarchical-context-recurrence",atom:atom("source_hierarchical_context_correspondence_by_recurring_parts",args,false),role_ids:roles,relations,worlds:worlds.clone(),refs:source_refs(&row["actualOriginalSourceFactReferences"],roots),original:vec![original],counter:opposition||!unique,strength:9});
  }
  for row in world["actualJointOriginalSourceRoleConfigurationTransitions"].as_array().into_iter().flatten(){stopped(c)?;if work==0{return Ok(());}work-=1;if row["actualConditionalSceneInterpretationId"]!=wid||row["actualJointSourceRoleAssignmentsAreConditional"]!=true||!supports(&row["actualOriginalSourceFactReferences"],roots){continue;}
   let mut roles=BTreeSet::new();let mut relations=strings(&row["actualOriginalSourceRoleRecurrenceRelationIds"]);let mut states=Vec::new();let mut valid=true;let mut refs=source_refs(&row["actualOriginalSourceFactReferences"],roots);
   for st in row["actualOriginalSourceConfigurationRelationStates"].as_array().into_iter().flatten(){if work==0{return Ok(());}work-=1;let Some(i)=st["actualOriginalStateComparisonIndex"].as_u64().and_then(|v|usize::try_from(v).ok())else{valid=false;break;};let Some(cmp)=comparisons.get(i)else{valid=false;break;};if !supports(&cmp["actualOriginalSourceFactReferences"],roots){valid=false;break;}
    let exa=&cmp["actualOriginalFirstSourceDepictionState"];let exb=&cmp["actualOriginalSecondSourceDepictionState"];relations.extend(state_relation_ids(exa));relations.extend(state_relation_ids(exb));refs.extend(source_refs(&cmp["actualOriginalSourceFactReferences"],roots));
    roles.extend(strings(&st["actualEarlierSourceRoleOccurrences"]));roles.extend(strings(&st["actualLaterSourceRoleOccurrences"]));
    states.push(json!([st["actualOriginalStatePredicate"],st["actualEarlierSourceRoleOccurrences"],st["actualLaterSourceRoleOccurrences"],st["actualEarlierSourceState"],st["actualLaterSourceState"]]));
   }
   if !valid||roles.len()<6||roles.iter().any(|id|!names.contains_key(id))||states.len()<2||!relations_valid(&relations,scene,roots){continue;}
   let mappings=row["actualOriginalSourceRoleTrajectoryMembers"].as_array().into_iter().flatten().filter_map(|r|Some([r["actualEarlierOriginalSourceOccurrence"].as_str()?,r["actualLaterOriginalSourceOccurrence"].as_str()?])).collect::<Vec<_>>();if mappings.len()<3||mappings.iter().flatten().any(|id|!roles.contains(*id)){continue;}let anchor=vec![json!(mappings),json!(states),row["actualEarlierAndLaterSourceOrdinals"].clone()];let original=json!({"actualOriginalSourceConfigurationTransitionId":row["actualOriginalSourceConfigurationTransitionId"],"actualOriginalConfigurationTransitionReceiptDigest":hash(row),"actualConditionalSceneInterpretationId":wid,"actualCompletePhysicalConfigurationOrCauseEstablished":false});let cost=crate::cognition::engineering::resident_bytes(&json!(anchor))?.saturating_add(crate::cognition::engineering::resident_bytes(&original)?).saturating_mul(2);if resident.saturating_add(cost)>memory{continue;}resident+=cost;
   add(all,Claim{class:"source-multirole-configuration-transition",atom:atom("source_ordered_relational_configuration_transition",anchor,false),role_ids:roles,relations,worlds:worlds.clone(),refs:dedup(refs),original:vec![original],counter:false,strength:11});
  }
  for row in comparisons{stopped(c)?;if work==0{return Ok(());}work-=1;let Some(kind)=row["actualOriginalSourceStateComparison"].as_str()else{continue};if !matches!(kind,"conditional-ordered-source-state-change"|"source-state-difference-without-original-recording-order"|"conditional-ordered-source-attributed-value-difference"|"source-attributed-value-difference-without-original-recording-order"|"competing-source-state-interpretations"){continue;}let Some(pred)=row["actualSourceStateKey"]["predicate"].as_str().filter(|v|safe(v))else{continue};if row["actualConditionalSceneInterpretationId"]!=wid||!supports(&row["actualOriginalSourceFactReferences"],roots){continue;}
   let a=&row["actualOriginalFirstSourceDepictionState"];let b=&row["actualOriginalSecondSourceDepictionState"];let order=&row["actualSourceDepictionOrderEvidence"];let (old,new,witness,reverse)=match order["actualSourceOrderInterpretation"].as_str(){Some("first-original-source-recording-ordinal-earlier")=>(a,b,Some(&order["actualFirstEarlierRecordingOrderWitnesses"]),false),Some("second-original-source-recording-ordinal-earlier")=>(b,a,Some(&order["actualSecondEarlierRecordingOrderWitnesses"]),true),_=>(a,b,None,false)};
   let old_ids=old["actualOriginalSourceCorrespondingRoleOccurrences"].as_array().map(Vec::as_slice).unwrap_or(&[]);let new_ids=new["actualOriginalSourceCorrespondingRoleOccurrences"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut roles=strings(&old["actualOriginalSourceCorrespondingRoleOccurrences"]);roles.extend(strings(&new["actualOriginalSourceCorrespondingRoleOccurrences"]));if old_ids.is_empty()||old_ids.len()!=new_ids.len()||roles.len()<2||roles.iter().any(|v|!names.contains_key(v)){continue;}
   let before=comparison_states(old);let after=comparison_states(new);if before.is_empty()||after.is_empty(){continue;}
   let mut ordinals=Value::Null;if let Some(witness)=witness{let times=witness.as_array().into_iter().flatten().filter(|w|w["actualAllRoleOccurrencesShareOriginalSourceOrderWitness"]==true&&supports(&w["actualOriginalSourceFactReferences"],roots)).filter_map(|w|{let v=&w["actualFirstAndSecondOriginalSourceOrdinals"];let(a,b)=(v[0].as_u64()?,v[1].as_u64()?);Some(if reverse{[b,a]}else{[a,b]})}).collect::<BTreeSet<_>>();if times.len()==1{ordinals=json!(times.first());}}
   let mut relations=strings(&row["actualOriginalSourceRoleRecurrenceRelationIds"]);relations.extend(state_relation_ids(old));relations.extend(state_relation_ids(new));if !relations_valid(&relations,scene,roots){continue;}
   let args=vec![json!(pred),json!(old_ids),json!(new_ids),json!(before),json!(after),ordinals,json!(kind)];let original=json!({"actualOriginalSourceStateComparisonDigest":hash(row),"actualConditionalSceneInterpretationId":wid,"actualOriginalSourceDepictionOrderEvidenceDigest":hash(order),"actualConditionalSourceRoleRecurrenceNotPhysicalIdentity":true});
   let cost=crate::cognition::engineering::resident_bytes(&json!(args))?.saturating_add(crate::cognition::engineering::resident_bytes(&original)?).saturating_mul(2);if resident.saturating_add(cost)>memory{continue;}resident+=cost;
   add(all,Claim{class:"source-temporal-role-state-comparison",atom:atom("source_ordered_role_state_comparison",args,false),role_ids:roles,relations,worlds:worlds.clone(),refs:source_refs(&row["actualOriginalSourceFactReferences"],roots),original:vec![original],counter:kind=="competing-source-state-interpretations",strength:8});
  }
 }
 Ok(())
}
/// A genuine earlier-only expectation is useful to an ordinary source
/// question even when no later response frame exists. Keep all independent
/// retained-model predictions for the same role as competing alternatives.
fn anticipated_response_claims(scene:&Value,names:&BTreeMap<String,NamedRole>,roots:&BTreeSet<String>,all_roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,c:&AtomicBool)->Result<(),String>{
 for(id,o)in scene["occurrences"].as_object().into_iter().flatten(){stopped(c)?;let Some(open)=o["sourceAttributes"].as_array().into_iter().flatten().find(|r|r["actualOriginalAntecedentOnlyProspectiveEpisode"]==true&&r["actualOriginalLaterRoleOutcomeUnobserved"]==true)else{continue;};let(Some(role),Some(t),Some(horizon))=(open["actualSourceCandidateAntecedentOccurrenceIds"][1].as_str(),open["actualOriginalSourceAntecedentOrdinal"].as_u64(),open["actualAntecedentOnlyAdaptiveOutcomeHorizonOrdinals"].as_u64())else{continue;};if !names.contains_key(role){continue;}let mut outcomes=BTreeSet::<String>::new();let mut original=Vec::new();let mut refs=Vec::new();for a in o["sourceAttributes"].as_array().into_iter().flatten(){let r=&a["actualConditionalOriginalAnticipatedResponseRule"];if a["actualNoLaterOutcomeObservation"]!=true||a["actualOriginalAnticipatedResponseRoleOccurrenceId"]!=role||!supports(&a["actualOriginalSourceFactReferences"],all_roots){continue;}
  let pred=if r["actualPriorSourceRuleTransferEvidenceRevalidated"]==true&&r["actualCurrentSourceDisjointEpisodeOutcomeComparison"]=="conditional-prior-rule-response-not-yet-observed"{r["actualOriginalConditionalPriorPrediction"].as_str()}else if r["actualOriginalLaterRoleOutcomeUnobserved"]==true&&r["actualCurrentPredictionUsesAntecedentOnlyEvidence"]==true&&r["actualCurrentOriginalSourceHeldOutsideFitAndSelection"]==true{r["conditionalEarlierOnlySemanticSourceOutcomePrediction"].as_str()}else{None};let Some(pred)=pred.filter(|v|safe(v))else{continue;};outcomes.insert(pred.into());original.push(json!({"actualOriginalSourceAnticipatedResponseWitnessDigest":hash(a),"actualOriginalSourceEpisodeOccurrenceId":id,"actualOriginalNoLaterResponseObserved":true}));refs.extend(source_refs(&a["actualOriginalSourceFactReferences"],all_roots));
 }if outcomes.is_empty()||!supports(&open["actualOriginalSourceFactReferences"],roots){continue;}let mut roles=BTreeSet::from([role.to_owned()]);if let Some(a)=open["actualSourceCandidateAntecedentOccurrenceIds"][0].as_str().filter(|a|names.contains_key(*a)){roles.insert(a.into());}
 let counter=outcomes.len()>1;add(all,Claim{class:"source-antecedent-only-predicted-response",atom:atom("event_source_conditional_projected_response_prediction",vec![json!(role),json!(outcomes),json!([t,t.saturating_add(horizon)])],false),role_ids:roles,relations:BTreeSet::new(),worlds:BTreeSet::new(),refs:dedup(refs),original,counter,strength:10});
 }Ok(())
}
fn semantic_claims(scene:&Value,names:&BTreeMap<String,NamedRole>,roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,c:&AtomicBool)->Result<(),String>{
    let worlds=scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let mut selections=BTreeMap::<&str,Vec<&Value>>::new();for w in worlds{for row in w["actualConditionalMeaningAssignments"].as_array().into_iter().flatten(){if let Some(h)=row["conditionalChosenSemanticHypothesisId"].as_str(){selections.entry(h).or_default().push(w);}}}
    let receipts=scene["actualNativeCompositionalSourceSemanticHypotheses"]["actualSourceConditionalCompositionalRelationHypotheses"].as_array().into_iter().flatten().filter_map(|row|row["actualConditionalNativeSemanticHypothesisId"].as_str().map(|id|(id,row))).collect::<BTreeMap<_,_>>();
    for h in scene["semanticHypotheses"].as_array().into_iter().flatten(){stopped(c)?;let(Some(id),Some(pred),Some(args))=(h["id"].as_str(),h["predicate"].as_str().filter(|v|safe(v)),h["subjects"].as_array())else{continue;};
        if h["alternativeGroup"].as_str().is_some_and(|x|x.starts_with("native-current-discovered-schema-source:")||x.starts_with("native-source-event-localization-")){continue;}let mut participants=strings(&h["subjects"]);if participants.len()<2||participants.iter().any(|v|!names.contains_key(v))||!supports(&h["sourceFacts"],roots){continue;}
        let compatible=selections.get(id).into_iter().flatten().filter(|w|world_dependency(scene,w,h)).filter_map(|w|w["conditionalSceneInterpretationId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
        let mut relations=strings(&h["supportRelations"]);let contrary=strings(&h["counterRelations"]);relations.extend(contrary.iter().cloned());relations.extend(strings(&h["conditionalReferenceRelations"]));relations.extend(strings(&h["modelSourceEvidenceRelations"]));
        if !relations_valid(&relations,scene,roots){continue;}
        let conditional=h["status"]!="attributed";let selected=!compatible.is_empty();
        // A nonselected current hypothesis must possess a real original
        // semantic relation/attributed receipt; merely matching vocabulary
        // or being near another source region is insufficient for this row.
        if !selected&&conditional&&h["priorTransferId"].is_null()&&relations.is_empty(){continue;}
        let class=if !conditional{"attributed-source-semantic-relation"}else if selected{"joint-conditional-source-semantic-relation"}else{"unresolved-source-semantic-alternative"};
        let strength=if !conditional{8}else if selected{9}else{5};
        let mut original=vec![json!({"actualOriginalSemanticHypothesisId":id,"actualOriginalSemanticHypothesisDigest":hash(h),"actualConditionalSemanticAlternativeGroup":h["alternativeGroup"],"actualCounterSourceRelationIds":contrary,"sourceWorldSelectionRequiredForConditionalClaim":conditional})];
        let mut refs=source_refs(&h["sourceFacts"],roots);let mut projected=atom(pred,args.clone(),h["negative"]==true);
        // A relational abstraction can have more than two participants. The
        // actual connected source role witness carries the third region; do
        // not flatten its meaningful context into an artificial binary verb.
        for rid in h["modelSourceEvidenceRelations"].as_array().into_iter().flatten().filter_map(Value::as_str){let r=&scene["relations"][rid];let Some(receipt)=receipts.get(id)else{continue;};if receipt["actualOriginalSourceRoleOccurrences"]!=h["subjects"]||receipt["actualSourceNativeConditionalRelationPredicate"]!=pred||receipt["actualSourceModelCompositionRelationId"]!=rid||receipt["actualOriginalSourceFactReferences"]!=h["sourceFacts"]{continue;}let required=&receipt["actualCurrentOriginalSourceNativeModelEvidence"];
          let e=r["sourceAttributes"].as_array().into_iter().flatten().filter(|w|w["actualRevalidatedConnectedSourceInteractionContext"]==true&&w["conditionalQualifiedCurrentSourceModelRelationEvidence"]==true).map(|w|&w["actualNativeCompositionalRelationWitness"]).find(|w|*w==required&&w["actualSharedInteractionThroughThirdRegionNotDirectOuterRoleRelation"]==true);
          let Some(e)=e else{continue;};let(Some(a),Some(b),Some(mid))=(r["from"].as_str(),r["to"].as_str(),e["actualSharedOriginalSourceRole"]["actualSourceViewIndex"].as_u64())else{continue;};if !participants.contains(a)||!participants.contains(b){continue;}
          let original_root=root(scene,a);let node=format!("{original_root}:actual-original-source-view:{mid}");let center=e["actualSharedOriginalSourceRole"]["actualNormalizedSourceCropBox"].clone();
          let Some((mid,o))=scene["occurrences"].as_object().into_iter().flatten().find(|(key,o)|names.contains_key(*key)&&o["sourceNode"]==node&&o["sourceRoot"]==original_root&&o["scope"]==scene["occurrences"][a]["scope"]&&o["normalizedBounds"]==center&&supports(&o["sourceFacts"],roots))else{continue;};
          if mid==a||mid==b||h["subjects"].as_array().is_some_and(|x|x.len()>2)&&h["subjects"][1]!=mid.as_str(){continue;}let motifs=e["actualSourceDerivedConnectorMotif"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|x|safe(x)).collect::<Vec<_>>();if motifs.len()!=2{continue;}
          let Some(context)=e["actualIndependentSourceSceneContextPhrases"].as_array().and_then(|v|v.first()).and_then(|v|v["conditionalSourceInteractionContextPhrase"].as_str()).filter(|v|safe(v))else{continue;};
          participants.insert(mid.clone());refs.extend(source_refs(&o["sourceFacts"],roots));original.push(json!({"actualOriginalSourceRoleInteractionRelationId":rid,"actualOriginalSourceInteractionContextWitnessDigest":hash(e),"actualOriginalSourceCentralParticipantOccurrenceId":mid,"actualOriginalSourceContextConnectorMotif":motifs,"actualOriginalSourceContextSemanticPhrase":context}));projected=atom("source_interaction_context",vec![json!(a),json!(mid),json!(b),json!(motifs),json!(context)],h["negative"]==true);break;
        }
        add(all,Claim{class,atom:projected,role_ids:participants,relations,worlds:compatible,refs:dedup(refs),original,counter:!contrary.is_empty(),strength});
    }Ok(())
}
/// A directly observed conditional native proposition can answer any
/// precisely bound original native goal, without requiring a second
/// specialist caption or a fabricated derived rule. Revalidate exact
/// clause, argument structure, role occurrence and observed-source proof.
fn exact_goal_matches(relevance:&Value,cl:&Clause)->Vec<Value>{
 relevance["actualConditionalGoalArgumentMatches"].as_array().into_iter().flatten().filter(|r|{
  let goal=&r["actualOriginalNativeGoalClauseWitness"];
  goal["actualOriginalNativeGoalClauseSpan"]==json!([cl.start,cl.end])&&cl.native["atoms"].as_array().into_iter().flatten().any(|a|a==&goal["actualOriginalNativeGoalClauseAtom"])&&r["actualNativeGoalPredicateArityMatch"]==true&&r["actualIncompatibleNativeArgumentCount"]==0&&r["actualUnresolvedSourceGoalReferentCount"]==0&&r["actualCurrentGoalProofPriority"].as_u64().unwrap_or(0)>=1000
 }).cloned().collect()
}
fn direct_goal_claims(scene:&Value,cl:&Clause,roots:&BTreeSet<String>,all_roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,c:&AtomicBool)->Result<(),String>{
 for w in scene["actualSourceConditionedHigherOrderReasoning"]["actualConditionalSourceWorldProofs"].as_array().into_iter().flatten(){let Some(wid)=w["actualConditionalSceneInterpretationId"].as_str()else{continue;};
  for p in w["actualCurrentGoalConditionedNativePremiseProofs"].as_array().into_iter().flatten(){stopped(c)?;if p["actualOriginalCurrentGoalNativePremise"]!=true||p["actualGoalConditionedPremiseNotNativeRuleConclusionOrWorldFact"]!=true{continue;}let a=&p["actualConditionalInferredAtom"];let Some(pred)=a["predicate"].as_str().filter(|p|safe(p))else{continue};if pred.starts_with("event_"){continue;}
   let matches=exact_goal_matches(&p["actualExactOriginalGoalProofActivation"],cl);if matches.is_empty(){continue;}
   let mut actual=BTreeSet::new();ids_from(&a["arguments"],scene,roots,&mut actual);if actual.is_empty()||actual!=strings(&p["actualBoundSourceOccurrenceIds"]){continue;}
   let witness=&p["actualOriginalSourceConditionedPremiseWitness"];let refs=&witness["actualSourceFactReferences"];if witness["notAdmittedWorldFact"]!=true||!supports(refs,all_roots){continue;}
   let proof_roots=strings(&p["actualOriginalProofSourceRoots"]);if proof_roots.is_empty()||!proof_roots.is_subset(all_roots){continue;}
   let mut relations=BTreeSet::new();let canonical=&witness["actualCanonicalSceneWitness"];for k in ["actualSceneRelationId","actualOriginalSourceRelationId"]{if let Some(id)=canonical[k].as_str().filter(|id|scene["relations"][*id].is_object()){relations.insert(id.to_owned());}}if !relations_valid(&relations,scene,roots){continue;}
   let original=vec![json!({"actualOriginalNativeSourcePremiseBeliefId":p["actualConditionalNativeProofBeliefId"],"actualOriginalSourcePremiseDigest":hash(p),"actualOriginalNativeGoalExactStructuralMatches":matches,"actualOriginalProofSourceRoots":proof_roots,"actualCanonicalSceneWitness":canonical})];
   let class=if canonical["actualCrossSourceSchemaPredictionNotObservedRelationOrPhysicalFact"]==true{"native-goal-bound-schema-prediction"}else if canonical["actualRequiredSelectedCurrentSemanticCompositionPremises"].as_array().is_some_and(|x|!x.is_empty()){ "native-goal-bound-composed-source-prediction" }else{"native-goal-bound-observed-source-premise"};add(all,Claim{class,atom:a.clone(),role_ids:actual,relations,worlds:BTreeSet::from([wid.into()]),refs:source_refs(refs,all_roots),original,counter:false,strength:10});
  }
 }Ok(())
}
fn infer_claims(scene:&Value,roots:&BTreeSet<String>,all_roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,c:&AtomicBool)->Result<(),String>{
    for w in scene["actualSourceConditionedHigherOrderReasoning"]["actualConditionalSourceWorldProofs"].as_array().into_iter().flatten(){let Some(wid)=w["actualConditionalSceneInterpretationId"].as_str()else{continue;};
        for proof in w["actualConditionalHigherOrderConclusions"].as_array().into_iter().flatten(){stopped(c)?;let atom=&proof["actualConditionalInferredAtom"];let Some(pred)=atom["predicate"].as_str().filter(|v|safe(v))else{continue;};
            if pred.starts_with("source_scene_")||pred.starts_with("event_"){continue;}
            let claimed= strings(&proof["actualBoundSourceOccurrenceIds"]);let mut actual=BTreeSet::new();ids_from(&atom["arguments"],scene,roots,&mut actual);
            let proof_roots=strings(&proof["actualOriginalProofSourceRoots"]);if actual.is_empty()||actual!=claimed||proof_roots.is_empty()||!proof_roots.is_subset(all_roots){continue;}
            let mut proof_refs=Vec::new();let mut original=Vec::new();let mut valid=true;
            for p in proof["actualOriginalSourceConditionedPremises"].as_array().into_iter().flatten(){let refs=&p["actualSceneProofReference"]["actualSourceFactReferences"];if !supports(refs,all_roots){valid=false;break;}proof_refs.extend(source_refs(refs,all_roots));original.push(json!({"actualOriginalSourcePremiseId":p["actualConditionalScenePremiseId"],"actualOriginalPremiseAtom":p["actualNativeAtom"],"actualOriginalPremiseProofDigest":hash(&p["actualSceneProofReference"])}));}
            if !valid||proof_refs.is_empty(){continue;}
            let mut dependencies=BTreeSet::<String>::new();for p in proof["actualOriginalSourceConditionedPremises"].as_array().into_iter().flatten(){let witness=&p["actualSceneProofReference"]["actualCanonicalSceneWitness"];if let Some(id)=witness["actualSceneRelationId"].as_str().filter(|id|scene["relations"][*id].is_object()){dependencies.insert(id.into());}}
            if !relations_valid(&dependencies,scene,roots){continue;}
            let schema_prediction=proof["actualOriginalSourceConditionedPremises"].as_array().into_iter().flatten().any(|p|p["actualSceneProofReference"]["actualCanonicalSceneWitness"]["actualCrossSourceSchemaPredictionNotObservedRelationOrPhysicalFact"]==true);let composed_prediction=proof["actualOriginalSourceConditionedPremises"].as_array().into_iter().flatten().any(|p|p["actualSceneProofReference"]["actualCanonicalSceneWitness"]["actualRequiredSelectedCurrentSemanticCompositionPremises"].as_array().is_some_and(|x|!x.is_empty()));let independent=proof["actualNativeRuleWitnesses"].as_array().is_some_and(|a|a.iter().any(|r|r["genericImplementedStructuralAlgebraNotAcquiredDomainFact"]!=true&&r["actualRuleSourceRoots"].as_array().is_some_and(|s|!s.is_empty())))||!proof_roots.is_subset(roots);
            original.push(json!({"actualOriginalNativeProofBeliefId":proof["actualConditionalNativeProofBeliefId"],"actualOriginalConditionalProofDigest":hash(proof),"actualOriginalAcquiredRuleWitnessIds":proof["actualNativeRuleWitnesses"].as_array().into_iter().flatten().filter_map(|r|r["actualNativeRuleId"].as_str()).collect::<Vec<_>>(),"actualOriginalOpposingNativeProofWitnesses":proof["actualOpposingNativeProofWitnesses"],"actualOriginalProofSourceRoots":proof_roots}));
            add(all,Claim{class:if schema_prediction{"native-goal-bound-schema-prediction"}else if composed_prediction{"native-goal-bound-composed-source-prediction"}else if independent{"acquired-native-source-inference"}else{"source-structural-inference"},atom:atom.clone(),role_ids:actual,relations:dependencies,worlds:BTreeSet::from([wid.into()]),refs:dedup(proof_refs),original,counter:proof["actualOpposingProofInSameConditionalWorld"]==true,strength:if independent{10}else{5}});
        }
    }Ok(())
}
/// Combine actual native event predicate and participant premises only within
/// the same event, source scope and conditional interpretation. A scene's
/// subject, object and other semantic roles are not interchangeable labels.
fn event_claims(scene:&Value,roots:&BTreeSet<String>,all_roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,c:&AtomicBool)->Result<(),String>{
 for w in scene["actualSourceConditionedHigherOrderReasoning"]["actualConditionalSourceWorldProofs"].as_array().into_iter().flatten(){
  let Some(wid)=w["actualConditionalSceneInterpretationId"].as_str()else{continue;};let scope=hash(&w["actualSourceScope"]);
  let mut events=BTreeMap::<(String,String),Vec<(&Value,Vec<Value>)>>::new();
  for p in w["actualCurrentGoalConditionedNativePremiseProofs"].as_array().into_iter().flatten(){
   stopped(c)?;if p["actualOriginalCurrentGoalNativePremise"]!=true||p["actualGoalConditionedPremiseNotNativeRuleConclusionOrWorldFact"]!=true{continue;}
   let a=&p["actualConditionalInferredAtom"];if !matches!(a["predicate"].as_str(),Some("event_relation"|"event_argument")){continue;}
   let Some(id)=a["arguments"][0].as_str()else{continue;};
   if !p["actualConditionalBoundSourceSemanticEventIds"].as_array().is_some_and(|v|v.iter().any(|e|e==id)){continue;}
   let route=&p["actualOriginalSourceEventFrameProofRoute"];
   let Some(rid)=route["actualOriginalEventFrameProofRouteId"].as_str().filter(|v|pin(v))else{continue;};
   if route["actualOriginalSourceSemanticEventId"]!=id||route["actualRoleAssignmentsNotMergedAcrossSourceProofRoutes"]!=true||!p["actualConditionalNativeProofBeliefId"].as_str().is_some_and(|base|route["actualOriginalSourceEventFramePremiseIds"].as_array().into_iter().flatten().any(|v|v==base)){continue;}
   let refs=&p["actualOriginalSourceConditionedPremiseWitness"]["actualSourceFactReferences"];if !supports(refs,all_roots){continue;}
   events.entry((id.into(),rid.into())).or_default().push((p,source_refs(refs,all_roots)));
  }
  let mut competing_routes=BTreeMap::<String,BTreeSet<String>>::new();for ((event,route),_) in &events{competing_routes.entry(event.clone()).or_default().insert(route.clone());}
  for ((event,route_id),rows) in events{
   let Some(route)=rows.first().map(|r|&r.0["actualOriginalSourceEventFrameProofRoute"])else{continue;};
   if rows.iter().any(|r|r.0["actualOriginalSourceEventFrameProofRoute"]!=*route){continue;}
   let mut participants=BTreeMap::<(String,String,bool),Vec<&Value>>::new();let mut predicates=BTreeMap::<(String,bool),Vec<&Value>>::new();
   let mut delivered=BTreeSet::<String>::new();
   for (p,_) in &rows{let a=&p["actualConditionalInferredAtom"];let sign=a["negative"]==true;let Some(base)=p["actualConditionalNativeProofBeliefId"].as_str()else{continue;};
    match a["predicate"].as_str(){
    Some("event_argument")=>{let(Some(role),Some(id))=(a["arguments"][1].as_str().filter(|v|safe(v)),a["arguments"][2].as_str())else{continue;};
     if exact(&scene["occurrences"][id],roots)&&route["actualOriginalSourceEventRoleBindings"].as_array().into_iter().flatten().any(|v|v==&json!([role,id,sign]))&&route["actualOriginalSourceEventArgumentPremiseIds"].as_array().into_iter().flatten().any(|v|v==base){participants.entry((role.into(),id.into(),sign)).or_default().push(*p);delivered.insert(base.into());}
    },Some("event_relation")=>if let Some(pred)=a["arguments"][1].as_str().filter(|v|safe(v)){
     if route["actualOriginalSourceEventPredicateAlternatives"].as_array().into_iter().flatten().any(|v|v==&json!([pred,sign]))&&route["actualOriginalSourceEventPredicatePremiseIds"].as_array().into_iter().flatten().any(|v|v==base){predicates.entry((pred.into(),sign)).or_default().push(*p);delivered.insert(base.into());}
    },_=>{}}
   }
   let role_ids=participants.keys().map(|(_,id,_)|id.clone()).collect::<BTreeSet<_>>();if role_ids.is_empty(){continue;}
   let participant_arguments=participants.keys().map(|(r,id,neg)|json!({"role":r,"occurrence":id,"negative":neg})).collect::<Vec<_>>();
   let participant_counter=participants.keys().any(|(r,id,neg)|participants.contains_key(&(r.clone(),id.clone(),!*neg)));
   let competing_predicates=predicates.keys().cloned().collect::<BTreeSet<_>>();
   let expected=strings(&route["actualOriginalSourceEventArgumentPremiseIds"]);let complete=!expected.is_empty()&&expected.is_subset(&delivered);
   let refs=dedup(rows.iter().filter(|(p,_)|p["actualConditionalNativeProofBeliefId"].as_str().is_some_and(|id|delivered.contains(id))).flat_map(|(_,r)|r.clone()).collect());
   let locations=rows.iter().filter(|(p,_)|p["actualConditionalNativeProofBeliefId"].as_str().is_some_and(|id|delivered.contains(id))).map(|(p,_)|json!({"actualOriginalNativeScenePremiseAtom":p["actualConditionalInferredAtom"],"actualOriginalNativeSourcePremiseBeliefId":p["actualConditionalNativeProofBeliefId"],"actualOriginalSourcePremiseDigest":hash(p),"actualOriginalEventGoalArgumentMatches":p["actualExactOriginalGoalProofActivation"]["actualConditionalGoalArgumentMatches"],"actualOriginalEventContextGoalClauseWitnesses":p["actualContextualOriginalSceneEventAdmission"]})).collect::<Vec<_>>();
   let alternatives=competing_routes.get(&event).cloned().unwrap_or_default();
   for ((pred,negative),_) in predicates{
    let mut original=locations.clone();original.push(json!({"actualOriginalSourceSemanticEventIdentity":event,"actualOriginalEventScopeDigest":scope,"actualOriginalSourceEventFrameProofRoute":route,"actualOriginalSelectedEventFrameRouteIdentity":route_id,"actualCompetingOriginalSourceEventFrameProofRouteIds":alternatives,"actualOriginalEventFrameArgumentPremiseInventoryDelivered":complete,"actualUndeliveredEventArgumentPremiseIds":expected.difference(&delivered).collect::<Vec<_>>(),"actualCompetingEventPredicates":competing_predicates,"actualOriginalConditionalSourceWorld":wid}));
    // Distinct participant assignments remain distinct claim atoms.
    // Identical complete frame readings may retain both source routes.
    add(all,Claim{class:"source-event-frame",atom:atom("event_frame",vec![json!(pred),json!(participant_arguments),json!(event)],negative),role_ids:role_ids.clone(),relations:BTreeSet::new(),worlds:BTreeSet::from([wid.into()]),refs:refs.clone(),original,counter:participant_counter||competing_predicates.contains(&(pred.clone(),!negative)),strength:if complete{9}else{6}});
   }
  }
 }Ok(())
}
/// Admit whole-source contextual semantics separately from localized role
/// labels. Actual source concept evidence for a complete arrangement can
/// matter to an explanation even when none of its object names is resolved.
/// Communicate native scene-level hierarchy and relation composition from
/// the same shared source organization used by conditional native proofs.
/// A context-to-context statement names the actual participating children
/// and membership paths; it is not a fabricated direct or causal relation.
fn hierarchical_claims(scene:&Value,names:&BTreeMap<String,NamedRole>,roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,c:&AtomicBool)->Result<(),String>{
 let h=&scene["actualNativeHierarchicalSceneUnits"];if h["schema"]!="asterion.control.native-source-hierarchical-scene-units/1"||h["originalSceneHierarchyNotPhysicalIdentity"]!=true||h["contextConnectionNotDirectPhysicalRelationOrCause"]!=true{return Ok(());}
 let memberships=h["memberships"].as_array().into_iter().flatten().filter_map(|m|m["id"].as_str().map(|id|(id,m))).collect::<BTreeMap<_,_>>();
 for u in h["units"].as_array().into_iter().flatten(){stopped(c)?;let(Some(anchor),Some(family))=(u["anchor"].as_str().filter(|id|names.contains_key(*id)),u["family"].as_str())else{continue;};let ids=strings(&u["memberIds"]);if ids.len()<2||ids.iter().any(|id|!names.contains_key(id)){continue;}
  if family=="projected-enclosure"&&role_quality(&names[anchor])==0&&ids.iter().all(|id|text_occurrence(&scene["occurrences"][id])||role_quality(&names[id])==0){continue;}
  let worlds=strings(&u["worlds"]);let mut relations=BTreeSet::<String>::new();let mut refs=Vec::new();let mut witness=Vec::new();let mut valid=true;
  for id in u["membershipIds"].as_array().into_iter().flatten().filter_map(Value::as_str){let Some(m)=memberships.get(id)else{valid=false;break;};let Some(child)=m["child"].as_str()else{valid=false;break;};let w=strings(&m["worlds"]);if m["parent"]!=anchor||!ids.contains(child)||m["family"]!=family||!supports(&m["sourceFacts"],roots)||(!w.is_empty()&&(worlds.is_empty()||w.is_disjoint(&worlds))){valid=false;break;}
   relations.extend(strings(&m["originalRelationIds"]));refs.extend(source_refs(&m["sourceFacts"],roots));witness.push(json!({"actualOriginalNativeHierarchyMembershipId":id,"actualOriginalNativeHierarchyMembership":m}));}
  if !valid||witness.is_empty()||!relations_valid(&relations,scene,roots){continue;}let mut participants=ids.clone();participants.insert(anchor.into());
  add(all,Claim{class:"source-hierarchical-context-unit",atom:atom("represented_source_context_membership",vec![json!(anchor),json!(family),json!(ids)],false),role_ids:participants,relations,worlds,refs:dedup(refs),original:witness,counter:false,strength:if family=="projected-enclosure"{6}else{8}});
 }
 for r in h["liftedRelationships"].as_array().into_iter().flatten(){stopped(c)?;let(Some(a),Some(b),Some(x),Some(y),Some(p))=(r["firstContext"].as_str(),r["secondContext"].as_str(),r["firstOriginalRole"].as_str(),r["secondOriginalRole"].as_str(),r["originalPredicate"].as_str().filter(|x|safe(x)))else{continue;};let participants=BTreeSet::from([a.to_owned(),b.to_owned(),x.to_owned(),y.to_owned()]);if participants.iter().any(|id|!names.contains_key(id))||!supports(&r["sourceFacts"],roots){continue;}
  let world=strings(&r["worlds"]);let mut valid=true;for (start,target,path)in [(x,a,&r["firstContextPath"]),(y,b,&r["secondContextPath"])]{let Some(list)=path.as_array()else{valid=false;break;};let mut at=start;for id in list.iter().filter_map(Value::as_str){let Some(m)=memberships.get(id)else{valid=false;break;};let Some(parent)=m["parent"].as_str()else{valid=false;break;};if m["child"]!=at||!supports(&m["sourceFacts"],roots){valid=false;break;}let choices=strings(&m["worlds"]);if !choices.is_empty()&&(world.is_empty()||world.is_disjoint(&choices)){valid=false;break;}at=parent;}if at!=target{valid=false;break;}}
  let relations=strings(&r["relationIds"]);if !valid||!relations_valid(&relations,scene,roots){continue;}
  add(all,Claim{class:"hierarchical-source-context-relation",atom:atom("source_scene_contextual_relation_through_parts",vec![json!(a),json!(x),json!(p),json!(y),json!(b)],r["negative"]==true),role_ids:participants,relations,worlds:world,refs:source_refs(&r["sourceFacts"],roots),original:vec![json!({"actualOriginalNativeHierarchyContextRelationId":r["id"],"actualOriginalNativeHierarchicalContextRelation":r,"actualOriginalHierarchyContextPathsNotDirectConnection":true})],counter:r["counter"]==true,strength:if x!=a&&y!=b{10}else{7}});
 }
 // A selected original n-ary relationship retains a choice of contextual
 // ancestries per role, without imposing a binary interpretation or taking
 // the Cartesian product of paths from mutually exclusive source worlds.
 let hypotheses=scene["semanticHypotheses"].as_array().into_iter().flatten().filter_map(|v|v["id"].as_str().map(|id|(id,v))).collect::<BTreeMap<_,_>>();
 for r in h["multiRoleRelationships"].as_array().into_iter().flatten(){stopped(c)?;
  let (Some(hid),Some(pred),Some(role_rows))=(r["originalHypothesis"].as_str(),r["originalPredicate"].as_str().filter(|v|safe(v)),r["orderedRoles"].as_array())else{continue;};let Some(original)=hypotheses.get(hid)else{continue;};
  let Some(subjects)=original["subjects"].as_array().filter(|list|list.len()>2&&list.len()==role_rows.len())else{continue;};if original["predicate"]!=pred||r["negative"]!=original["negative"]||!supports(&r["sourceFacts"],roots){continue;}
  let worlds=strings(&r["worlds"]);let relations=strings(&r["relationIds"]);if worlds.is_empty()||!relations_valid(&relations,scene,roots){continue;}let mut participants=BTreeSet::<String>::new();let mut contextual_roles=Vec::<Value>::new();let mut valid=true;let mut all_paths=Vec::<Value>::new();
  for (i,(role_row,subject)) in role_rows.iter().zip(subjects).enumerate(){let Some(id)=subject.as_str().filter(|id|names.contains_key(*id))else{valid=false;break;};if role_row["originalSourceRole"]!=id||role_row["roleOrdinal"].as_u64()!=Some(i as u64){valid=false;break;}participants.insert(id.into());let mut options=BTreeSet::<String>::new();
   for path in role_row["contextAlternatives"].as_array().into_iter().flatten(){let Some(context)=path["sourceContext"].as_str().filter(|id|names.contains_key(*id))else{continue;};let choices=strings(&path["worlds"]);if !choices.is_empty()&&choices.is_disjoint(&worlds){continue;}let Some(steps)=path["sourceMembershipPath"].as_array().filter(|list|!list.is_empty())else{continue;};
    let mut at=id;let mut path_ok=true;for step in steps{let Some(m)=step.as_str().and_then(|v|memberships.get(v))else{path_ok=false;break;};let Some(parent)=m["parent"].as_str()else{path_ok=false;break;};let w=strings(&m["worlds"]);if m["child"]!=at||!supports(&m["sourceFacts"],roots)||(!w.is_empty()&&(worlds.is_disjoint(&w)||(!choices.is_empty()&&choices.is_disjoint(&w)))){path_ok=false;break;}at=parent;}
    if !path_ok||at!=context||context==id{continue;}participants.insert(context.into());options.insert(context.into());all_paths.push(json!({"actualOriginalSourceRole":id,"actualOriginalSourceHierarchicalContextPath":path}));
   }contextual_roles.push(json!(options));
  }if !valid||all_paths.is_empty(){continue;}
  all_paths.push(json!({"actualOriginalNativeHierarchicalMultiRoleRelationship":r,"actualOriginalSourceSemanticHypothesisId":hid,"sourceContextChoicesNotDirectPhysicalRelationOrCause":true}));
  add(all,Claim{class:"hierarchical-source-multirole-relation",atom:atom("source_scene_multirole_relation_with_contexts",vec![json!(pred),json!(subjects),json!(contextual_roles)],r["negative"]==true),role_ids:participants,relations,worlds,refs:source_refs(&r["sourceFacts"],roots),original:all_paths,counter:r["counter"]==true,strength:10});
 }Ok(())
}
/// Derive purpose-relevant structural roles from complete admitted original
/// source networks. Articulation/cycle evidence is not a physical or causal
/// conclusion. Exact components remain separate across competing worlds.
fn topology_claims(scene:&Value,names:&BTreeMap<String,NamedRole>,roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,c:&AtomicBool)->Result<(),String>{
 let top=&scene["actualNativeOriginalSourceTopologicalRoles"];if top["schema"]!="asterion.control.native-original-source-topological-roles/1"||top["structuralConsequenceNotPhysicalCausation"]!=true||top["originalHyperedgesNotObservedObjects"]!=true{return Ok(());}
 let hypotheses=scene["semanticHypotheses"].as_array().into_iter().flatten().filter_map(|h|h["id"].as_str().map(|id|(id,h))).collect::<BTreeMap<_,_>>();
 for component in top["components"].as_array().into_iter().flatten(){stopped(c)?;let ids=strings(&component["originalSourceRoles"]);if ids.len()<2||ids.iter().any(|id|!names.contains_key(id))||component["completeForAdmittedNetwork"]!=true||!supports(&component["sourceFacts"],roots){continue;}let Some(family)=component["networkFamily"].as_str()else{continue;};let worlds=component["conditionalSceneWorld"].as_str().map(|w|BTreeSet::from([w.to_owned()])).unwrap_or_default();
  let mut relations=BTreeSet::<String>::new();let mut valid=true;for edge in component["originalSourceEdges"].as_array().into_iter().flatten(){let roles=strings(&edge["orderedSourceRoles"]);if roles.len()<2||!roles.is_subset(&ids)||!supports(&edge["sourceFacts"],roots){valid=false;break;}let er=strings(&edge["sourceRelationIds"]);if !relations_valid(&er,scene,roots){valid=false;break;}if let Some(hid)=edge["originalHypothesisId"].as_str(){let Some(h)=hypotheses.get(hid)else{valid=false;break;};if h["subjects"]!=edge["orderedSourceRoles"]||h["negative"]==true||!supports(&h["sourceFacts"],roots){valid=false;break;}}else if er.is_empty(){valid=false;break;}relations.extend(er);}
  if !valid||component["originalSourceEdges"].as_array().is_none_or(|x|x.is_empty()){continue;}
  let refs=source_refs(&component["sourceFacts"],roots);let original=vec![json!({"actualOriginalSourceTopologicalComponent":component,"sourceNetworkNotPhysicalCausalSystem":true})];
  for row in component["articulationRoles"].as_array().into_iter().flatten(){let Some(role)=row["sourceRole"].as_str().filter(|id|ids.contains(*id))else{continue;};let peers=strings(&row["representativeOriginalRoles"]);let n=row["separatedOriginalRoleGroupCount"].as_u64().unwrap_or(0);if n<2||n as usize!=peers.len()||!peers.is_subset(&ids)||peers.contains(role){continue;}let mut participants=peers.clone();participants.insert(role.into());add(all,Claim{class:"source-topological-articulation-role",atom:atom("source_network_articulation_role",vec![json!(role),json!(family),json!(n),json!(peers)],false),role_ids:participants,relations:relations.clone(),worlds:worlds.clone(),refs:refs.clone(),original:original.clone(),counter:false,strength:11});}
  for cycle in component["mutuallyDirectionReachableRoleGroups"].as_array().into_iter().flatten(){let roles=strings(&cycle["originalSourceRoles"]);let cr=strings(&cycle["directedOriginalRelationIds"]);if roles.len()<2||!roles.is_subset(&ids)||cr.is_empty()||!cr.is_subset(&relations){continue;}add(all,Claim{class:"source-topological-directed-cycle",atom:atom("source_network_mutually_reachable_directed_roles",vec![json!(roles)],false),role_ids:roles,relations:cr,worlds:worlds.clone(),refs:refs.clone(),original:original.clone(),counter:false,strength:10});}
  if ids.len()>2{add(all,Claim{class:"source-topological-connected-component",atom:atom("source_network_connected_roles",vec![json!(family),json!(ids)],false),role_ids:ids,relations,worlds,refs,original,counter:false,strength:7});}
 }Ok(())
}
/// Original source-node context may be significant even when no unique
/// projection/localization exists (a recording event, contextual acquired
/// scene phrase or source text between observations). Expose it as such in
/// ordinary explanations, rather than silently dropping it or assigning
/// its name to an arbitrary region.
fn unlocalized_context_claims(scene:&Value,names:&BTreeMap<String,NamedRole>,roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,c:&AtomicBool)->Result<(),String>{
 for context in scene["actualNativeOriginalUnlocalizedSourceNodeContexts"].as_array().into_iter().flatten(){stopped(c)?;let (Some(id),Some(root0))=(context["id"].as_str(),context["sourceRoot"].as_str())else{continue;};if !roots.contains(root0)||context["sourceContextNotLocalProjectedMeasurement"]!=true||!supports(&context["sourceFacts"],roots){continue;}
  let mut related=strings(&context["relatedOriginalProjectedOccurrenceIds"]);related.retain(|id|names.contains_key(id)&&root(scene,id)==root0);if related.is_empty(){
   // An original source-root context can accompany its own original
   // observations, but this anchor is explanation scope only, never the
   // purported location of the context.
   if let Some((id,_))=scene["occurrences"].as_object().into_iter().flatten().filter(|(id,o)|names.contains_key(*id)&&o["sourceRoot"]==root0).max_by_key(|(_,o)|coord(o).map(|b|(area(b)*100000.)as u64).unwrap_or(0)){related.insert(id.clone());}
  }if related.is_empty(){continue;}
  for cue in context["sourceCues"].as_array().into_iter().flatten(){let(Some(label),Some(authority))=(cue["text"].as_str().filter(|v|safe(v)),cue["authority"].as_str())else{continue;};if !supports(&cue["sourceFacts"],roots)||authority.contains("objective")||authority.contains("prior-memory")||authority.contains("user"){continue;}
   // Retain meaningful source readings and conceptual/event interpretations
   // rather than every diagnostic/provenance label or bookkeeping score.
   let text=authority.contains("ocr")||authority.contains("text")||authority.contains("speech")||authority.contains("caption");
   let semantic=authority.contains("phrase")||authority.contains("class-hypothesis")||authority.contains("semantic")||authority.contains("event")||authority.contains("role");
   if !text&&!semantic{continue;}add(all,Claim{class:"source-unlocalized-observation-context",atom:atom("source_context_label",vec![json!(id),json!(label),json!(authority)],false),role_ids:related.clone(),relations:BTreeSet::new(),worlds:BTreeSet::new(),refs:source_refs(&cue["sourceFacts"],roots),original:vec![json!({"actualOriginalSourceNodeContextId":id,"actualOriginalSourceNode":context["sourceNode"],"actualOriginalUnlocalizedSourceCue":cue,"actualSourceScopeAnchorNotCueLocation":related})],counter:false,strength:if text{6}else{5}});
  }
  for m in context["sourceAttributes"].as_array().into_iter().flatten(){let event=&m["actualNativeSourceEvent"];let(Some(kind),Some(start),Some(end))=(event["kind"].as_str().filter(|v|safe(v)),event["sourceStartOrdinal"].as_u64(),event["sourceEndOrdinal"].as_u64())else{continue;};if start>end||event["actualSourceTransitionWitnessCount"].as_u64().unwrap_or(0)==0||event["physicalWorldOrIntentEstablished"]!=false||m["actualCanonicalOriginalGraphMeasurementDigest"].as_str().is_none_or(|v|!pin(v)){continue;}
   add(all,Claim{class:"source-unlocalized-event-context",atom:atom("source_context_observed_event",vec![json!(id),json!(kind),json!([start,end])],false),role_ids:related.clone(),relations:BTreeSet::new(),worlds:BTreeSet::new(),refs:source_refs(&context["sourceFacts"],roots),original:vec![json!({"actualOriginalSourceNodeContext":id,"actualOriginalNativeSourceEvent":event,"actualOriginalSourceEventMeasurement":m,"actualSourceScopeAnchorNotEventLocation":related})],counter:false,strength:8});
  }
 }Ok(())
}
fn contextual_claims(scene:&Value,names:&BTreeMap<String,NamedRole>,roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,c:&AtomicBool)->Result<(),String>{
 for id in names.keys(){stopped(c)?;let o=&scene["occurrences"][id];let Some(b)=coord(o)else{continue;};let Some(pin0)=o["scope"]["pin"].as_str()else{continue;};let mut meanings=BTreeMap::<String,(f64,Value)>::new();
  for a in o["sourceAttributes"].as_array().into_iter().flatten(){let view=&a["actualOriginalSourceViewReceipt"];if view["viewKind"]!="whole-source-frame"||view["originalSourceRasterSha256"]!=pin0||view["normalizedSourceCropBox"]!=json!(b){continue;}
   for r in a["actualNativeWholeSourceContextualConceptCandidates"].as_array().into_iter().flatten(){let cmp=&r["actualWholeSourceContextualComparison"];let Some(name)=r["conditionalSourceRolePhrase"].as_str().filter(|v|safe(v))else{continue;};let (Some(contrast),Some(margin),Some(held))=(cmp["actualWholeSourceConceptContrast"].as_f64(),cmp["actualWholeMinusLocalSourceConceptContrast"].as_f64(),r["actualLeaveOneSourcePairOutAttributionOrderingRate"].as_f64())else{continue;};
    if !(contrast>=0.5&&margin>0.08&&held>=0.7)||r["actualOriginalSourceRasterSha256"]!=pin0||r["actualNormalizedSourceCropBox"]!=json!(b)||r["actualDerivedSourceCropSha256"]!=view["actualCropRasterSha256"]||r["actualIndependentFitAnalogueSupportCount"].as_u64().unwrap_or(0)<3||r["actualCorpusConceptBasisSha256"].as_str().is_none_or(|v|!pin(v))||r["actualExactOriginalRoleCandidateReceiptSha256"].as_str().is_none_or(|v|!pin(v))||r["conditionalWholeSourceContextualMeaningSupported"]!=true||r["wholeSourceContextualMeaningNotLocalizedObjectOrPhysicalSceneTruth"]!=true{continue;}
    let score=contrast*margin*held;let witness=json!({"conditionalWholeSourceContextualMeaning":name,"actualOriginalSourceContextualConceptBasisSha256":r["actualCorpusConceptBasisSha256"],"actualExactOriginalSourceContextualRoleReceiptSha256":r["actualExactOriginalRoleCandidateReceiptSha256"],"actualWholeSourceContextualComparison":cmp,"actualOriginalSourceCurrentCropSha256":view["actualCropRasterSha256"],"actualOriginalSourceLocalComparisonCropSha256":r["actualStrongestOriginalLocalSourceCropSha256"],"actualSourceQualificationNotClassIdentity":true});
    if meanings.get(name).is_none_or(|(old,_)|score>*old){meanings.insert(name.into(),(score,witness));}
   }
  }
  if meanings.is_empty(){continue;}let mut ranked=meanings.into_iter().collect::<Vec<_>>();ranked.sort_by(|a,b|b.1.0.total_cmp(&a.1.0).then(a.0.cmp(&b.0)));let names=ranked.iter().map(|(p,_)|p.clone()).collect::<Vec<_>>();let witnesses=ranked.into_iter().map(|(_,(_,w))|w).collect::<Vec<_>>();
  add(all,Claim{class:"whole-source-contextual-concept",atom:atom("conditional_whole_source_contextual_meanings",vec![json!(id),json!(names)],false),role_ids:BTreeSet::from([id.clone()]),relations:BTreeSet::new(),worlds:BTreeSet::new(),refs:source_refs(&o["sourceFacts"],roots),original:witnesses,counter:false,strength:8});
 }Ok(())
}
fn attachment_claims(scene:&Value,names:&BTreeMap<String,NamedRole>,roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,c:&AtomicBool)->Result<(),String>{
 for (target,n)in names {stopped(c)?;let complete=n.attached_text.values().any(|a|a.composite);for (text,a)in &n.attached_text{if complete&&!a.composite{continue;}let refs=source_refs(&json!(a.refs),roots);if refs.is_empty(){continue;}
  if a.composite{let mut role_ids=a.origins.clone();role_ids.insert(target.clone());role_ids.extend(a.projection_alias_of.iter().cloned());add(all,Claim{class:"conditional-source-composite-role-label",atom:atom("conditional_represented_composite_role_label",vec![json!(target),json!(text),json!(a.origins)],false),role_ids,relations:a.relations.clone(),worlds:BTreeSet::new(),refs,original:vec![json!({"actualOriginalCompositeLabelSourceOccurrences":a.origins,"actualStructurallyCorroboratedProjectedRoleOccurrence":target,"actualConditionalSourceTextReading":text,"actualOriginalSourceAttachmentRelationIds":a.relations,"actualIdenticalProjectedCoordinateAliasTargetIds":a.projection_alias_of,"actualCompleteOrderedSourceLabelUnit":true,"sourceAttachmentNotPhysicalClassIdentity":true})],counter:false,strength:8});}
  else{for origin in &a.origins{let mut ids=BTreeSet::from([origin.clone(),target.clone()]);ids.extend(a.projection_alias_of.iter().cloned());add(all,Claim{class:"conditional-source-label-binding",atom:atom("conditional_represented_role_label",vec![json!(origin),json!(target),json!(text)],false),role_ids:ids,relations:a.relations.clone(),worlds:BTreeSet::new(),refs:refs.clone(),original:vec![json!({"actualOriginalSourceTextOccurrence":origin,"actualStructurallyCorroboratedProjectedRoleOccurrence":target,"actualConditionalSourceTextReading":text,"actualOriginalSourceAttachmentRelationIds":a.relations,"actualIdenticalProjectedCoordinateAliasTargetIds":a.projection_alias_of,"sourceAttachmentNotPhysicalClassIdentity":true})],counter:false,strength:7});}}
 }}
 for r in scene["actualUnifiedSymbolReferenceInterpretation"]["actualSourceTextAndShapeReferenceAlternatives"].as_array().into_iter().flatten(){stopped(c)?;if r["actualUniqueStructurallyCorroboratedProjectedTarget"].is_string(){continue;}let(Some(origin),Some(text))=(r["actualSourceTextOccurrence"].as_str(),r["conditionalOriginalSourceText"].as_str().filter(|x|safe(x)))else{continue;};if !names.contains_key(origin)||!supports(&r["actualOriginalSourceTextFactReferences"],roots){continue;}
  let mut targets=BTreeSet::<String>::new();let mut refs=source_refs(&r["actualOriginalSourceTextFactReferences"],roots);let mut original=Vec::new();for a in r["actualConditionalCompetingTargetBindings"].as_array().into_iter().flatten(){let Some(id)=a["actualConditionalTargetOccurrence"].as_str().filter(|id|names.contains_key(*id)&&*id!=origin)else{continue;};if !supports(&a["actualOriginalSourceFactReferences"],roots){continue;}targets.insert(id.into());refs.extend(source_refs(&a["actualOriginalSourceFactReferences"],roots));original.push(json!({"actualCompetingProjectedTargetOccurrence":id,"actualOriginalSourceTargetWitnessDigest":hash(a),"actualOriginalSourceTargetFactReferences":a["actualOriginalSourceFactReferences"]}));}
  if targets.is_empty(){continue;}let mut roles=targets.clone();roles.insert(origin.into());add(all,Claim{class:"unresolved-source-label-binding",atom:atom("unresolved_represented_role_label",vec![json!(origin),json!(text),json!(targets)],false),role_ids:roles,relations:BTreeSet::new(),worlds:BTreeSet::new(),refs:dedup(refs),original,counter:false,strength:4});
 }Ok(())
}
/// Explain a newly acquired contextual role only when the exact original
/// source interpretation selected its own held-qualified conjunction.
/// An unadmitted/competing learned label remains an alternative, not a
/// user-facing assertion of class or physical object identity.
fn compositional_role_claims(scene:&Value,names:&BTreeMap<String,NamedRole>,all_roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let mut work=grant["work"].as_u64().unwrap_or(10000)/12;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/30;let mut resident=0u64;
 for world in scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten(){let Some(wid)=world["conditionalSceneInterpretationId"].as_str()else{continue;};
  for assignment in world["actualRoleAssignments"].as_array().into_iter().flatten(){stopped(c)?;if work==0{return Ok(());}work-=1;let(Some(id),Some(candidate))=(assignment["actualSourceOccurrenceId"].as_str(),assignment["conditionalChosenSourceRoleCandidateId"].as_str())else{continue;};let Some(label)=assignment["conditionalRolePhrase"].as_str().filter(|p|safe(p))else{continue;};
   if !names.contains_key(id){continue;}let factor=format!("source-acquired-contextual-role-conjunctive-world-qualification:{candidate}");if !world["actualContributingFactors"].as_array().into_iter().flatten().any(|f|f["factorKind"]==factor&&f["heuristicEvidenceContribution"].as_f64().is_some_and(|v|v>0.0&&v<=0.50)){continue;}
   for a in scene["occurrences"][id]["sourceAttributes"].as_array().into_iter().flatten(){let r=&a["actualNativeSourceContextualRoleProposal"];if r["actualCurrentOriginalSourceOccurrence"]!=id||r["conditionalNewSourceRolePhrase"]!=label||r["actualRoleCandidateRemainsConditionalAndCompetesWithUnknown"]!=true||!supports(&r["actualOriginalSourceFactReferences"],all_roots){continue;}
    let selected=world["actualConditionalMeaningAssignments"].as_array().into_iter().flatten().filter_map(|x|x["conditionalChosenSemanticHypothesisId"].as_str()).collect::<BTreeSet<_>>();let mut cues=Vec::new();let mut roles=BTreeSet::from([id.to_owned()]);
    for pair in r["actualIndependentOrJointHeldSourceRoleCueCombinations"].as_array().into_iter().flatten(){if !pair["actualRequiredCurrentConditionalSemanticHypothesisIds"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|h|selected.contains(h)){continue;}
     let mut compatible=true;for partner in pair["actualOriginalLinkedPartnerRoleEvidence"].as_array().into_iter().flatten(){let(Some(p),Some(role))=(partner[0].as_str(),partner[1].as_str())else{continue;};let w=&partner[2];if !w.is_object()||w["actualIndependentPartnerRoleWitnesses"].as_array().is_some_and(|x|!x.is_empty()){continue;}if w["actualIndependentPartnerLearnedRoleWitnesses"].as_array().is_some_and(|v|!v.is_empty())&&!world["actualRoleAssignments"].as_array().into_iter().flatten().any(|x|x["actualSourceOccurrenceId"]==p&&x["conditionalRolePhrase"].as_str().is_some_and(|x|normalized(x)==normalized(role))){compatible=false;break;}}
     if !compatible{continue;}for partner in pair["actualOriginalLinkedPartnerRoleEvidence"].as_array().into_iter().flatten(){if let Some(p)=partner[0].as_str().filter(|p|names.contains_key(*p)){roles.insert(p.into());}}
     cues.push(json!({"actualCurrentTypedPropertyOrRelationKeys":pair["actualCurrentTypedPropertyOrRelationKeys"],"actualOriginalLinkedPartnerRoleEvidence":pair["actualOriginalLinkedPartnerRoleEvidence"],"actualNativeHeldSourceAssociationIds":pair["actualFirstAndSecondHeldQualifiedAssociationIds"],"actualJointIndependentHeldSourceConjunctionWitnesses":pair["actualJointIndependentHeldSourceConjunctionWitnesses"],"actualCurrentCueEvidenceSharedSourceFact":pair["actualOriginalCurrentCueEvidenceSharedSourceFact"]}));
    }
    if cues.is_empty(){continue;}let original=json!({"actualOriginalSourceContextualRoleProposalId":r["actualOriginalSourceContextualRoleProposalId"],"actualExactSelectedSourceRoleCandidateId":candidate,"actualCompatibleCurrentConjunctionWitnesses":cues,"actualIndependentSourceRoleProposalNotPhysicalIdentity":true});
    let cost=crate::cognition::engineering::resident_bytes(&original)?.saturating_mul(2);if resident.saturating_add(cost)>memory{continue;}resident+=cost;
    add(all,Claim{class:"source-contextually-recognized-role",atom:atom("source_contextually_recognized_role",vec![json!(id),json!(label)],false),role_ids:roles,relations:BTreeSet::new(),worlds:BTreeSet::from([wid.to_owned()]),refs:source_refs(&r["actualOriginalSourceFactReferences"],all_roots),original:vec![original],counter:false,strength:9});
   }
  }
 }
 Ok(())
}
/// Native source role meaning and independently measured organization are
/// jointly useful only in the exact original goal scope. Surface actual
/// source visual communication constraints rather than prescribing taste
/// or deriving function from a grid/colour pattern alone.
fn goal_organization_claims(scene:&Value,cl:&Clause,names:&BTreeMap<String,NamedRole>,roots:&BTreeSet<String>,all_roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,focus:&BTreeSet<String>,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let mut work=grant["work"].as_u64().unwrap_or(10000)/12;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/30;let mut resident=0u64;
 let explanation=&scene["actualNativeVisualExplanationAssembly"];for row in explanation["actualGoalConditionedVisualCommunicationAnalysis"].as_array().into_iter().flatten(){stopped(c)?;if work==0{return Ok(());}work-=1;
  if row["actualOriginalObjectiveSpan"]!=json!([cl.start,cl.end])||!cl.native["atoms"].as_array().into_iter().flatten().any(|a|a==&row["actualOriginalNativeGoalObligation"])||!supports(&row["actualOriginalSourceFactReferences"],all_roots){continue;}
  let(Some(target),Some(wid))=(row["actualCurrentOriginalGoalSourceRoleOccurrence"].as_str(),row["actualConditionalSceneInterpretationId"].as_str())else{continue;};if !names.contains_key(target){continue;}
  let Some(scope)=scene["occurrences"][target]["scope"].as_object()else{continue;};if &row["actualOriginalSourceScope"]!=&json!(scope){continue;}
  let conditional=row["actualGoalReferenceAlternativesForArgument"].as_array().is_none_or(|a|a.len()!=1);
  let functional=row["actualExactNativeFunctionalGoalDependencyWitnesses"].as_array().is_some_and(|a|!a.is_empty());let mut comparison=Vec::new();let mut roles=BTreeSet::from([target.to_owned()]);
  for peer in row["actualGoalRoleVersusOtherProjectedVisualOrganizationComparisons"].as_array().into_iter().flatten(){if work==0{return Ok(());}work-=1;
   let Some(id)=peer["actualOtherOriginalSourceProjectionOccurrence"].as_str().filter(|id|names.contains_key(*id))else{continue;};let related=peer["actualOtherSourceParticipantInExactNativeFunctionalProof"]==true||peer["actualOtherExplicitGoalRoleCandidate"]==true;
   let mut channels=Vec::new();for cue in peer["actualOriginalRelativeObservedVisualChannelComparisons"].as_array().into_iter().flatten(){let Some(name)=cue["actualOriginalVisualOrganizationChannel"].as_str().filter(|v|safe(v))else{continue;};let(Some(lo),Some(hi))=(cue["actualGoalMinusOtherConditionalRankDifferenceInterval"][0].as_f64(),cue["actualGoalMinusOtherConditionalRankDifferenceInterval"][1].as_f64())else{continue;};if !lo.is_finite()||!hi.is_finite()||lo>hi||lo< -1.||hi>1.{continue;}if related||lo>0.||hi<0.{channels.push(json!([name,[lo,hi],if lo>0.{"goal-role-stronger"}else if hi<0.{"other-role-stronger"}else{"unresolved"}]));}}
   if channels.is_empty(){continue;}roles.insert(id.into());comparison.push(json!({"actualOtherOriginalSourceProjectionOccurrence":id,"actualOriginalPeerRelatedToNativeFunctionalGoal":related,"actualSourceRelativeVisualChannelComparisons":channels,"actualOriginalGroupingAlternatives":peer["actualOriginalCompetingGroupingWitnesses"]}));
  }
  if comparison.is_empty(){continue;}let args=vec![json!(target),json!(comparison),json!(conditional),json!(functional)];let original=json!({"actualOriginalGoalConditionedVisualCommunicationReceiptDigest":hash(row),"actualOriginalGoalObligationId":row["actualOriginalGoalObligationId"],"actualOriginalGoalSourceProjectionMeasurementCohortDigest":row["actualSourceVisualOrganizationMeasurementCohortDigest"],"actualOriginalNativeFunctionalGoalDependencyWitnesses":row["actualExactNativeFunctionalGoalDependencyWitnesses"],"actualRoleVisualEmphasisNotUserPreferenceOrPhysicalFunction":true});
  let cost=crate::cognition::engineering::resident_bytes(&json!(args))?.saturating_add(crate::cognition::engineering::resident_bytes(&original)?).saturating_mul(2);if resident.saturating_add(cost)>memory{continue;}resident+=cost;
  add(all,Claim{class:"source-goal-conditioned-visual-organization",atom:atom("source_goal_conditioned_visual_organization",args,false),role_ids:roles,relations:BTreeSet::new(),worlds:BTreeSet::from([wid.into()]),refs:source_refs(&row["actualOriginalSourceFactReferences"],all_roots),original:vec![original],counter:conditional,strength:10});
 }
 // Comparative source style uses distributions from independent observed
 // source scopes, not a named artistic genre, authorship or taste guess.
 if !cl.qualified.contains_key(&Need::Compare){return Ok(());}
 for row in scene["actualNativeVisualOrganization"]["actualIndependentSourceVisualStyleComparisons"].as_array().into_iter().flatten(){stopped(c)?;if work==0{return Ok(());}work-=1;if !supports(&row["actualOriginalSourceFactReferences"],all_roots){continue;}
  let Some(scopes)=row["actualIndependentOriginalVisualOrganizationScopes"].as_array().filter(|v|v.len()==2)else{continue;};let mut anchors=Vec::new();
  for scope in scopes{let chosen=focus.iter().find(|id|names.contains_key(*id)&&scene["occurrences"][*id]["scope"]==*scope).cloned().or_else(||if focus.is_empty(){names.keys().find(|id|scene["occurrences"][*id]["scope"]==*scope&&supports(&scene["occurrences"][*id]["sourceFacts"],roots)).cloned()}else{None});let Some(id)=chosen else{break;};anchors.push(id);}
  if anchors.len()!=2||anchors[0]==anchors[1]{continue;}
  let mut comparisons=Vec::new();for feature in row["actualSharedObservedStyleFeatureComparisons"].as_array().into_iter().flatten(){let Some(name)=feature["actualComparableOriginalStyleFeatureChannel"].as_str().filter(|v|safe(v))else{continue;};let Some(median)=feature["actualObservedQuantileComparisons"].as_array().into_iter().flatten().find(|q|q["actualSourceQuantile"].as_f64()==Some(0.5))else{continue;};let(Some(lo),Some(hi))=(median["actualSecondMinusFirstObservedFeatureInterval"][0].as_f64(),median["actualSecondMinusFirstObservedFeatureInterval"][1].as_f64())else{continue;};if !lo.is_finite()||!hi.is_finite()||lo>hi||lo< -1.||hi>1.{continue;}comparisons.push(json!({"actualStyleFeature":name,"actualOriginalMedianDifferenceInterval":[lo,hi],"actualConditionalAdmittedProjectionCohortDifferenceInterval":median["actualConditionalAdmittedProjectionCohortDifferenceInterval"],"actualOriginalFeatureCoverage":feature["actualFirstAndSecondFeatureCoverage"]}));}
  if comparisons.is_empty(){continue;}let args=vec![json!(anchors),json!(comparisons)];let original=json!({"actualOriginalIndependentSourceStyleComparisonReceiptDigest":hash(row),"actualComparedOriginalSourceScopes":scopes,"actualSourceScopeAnchorsNotObjectCorrespondence":true,"actualSourceStyleDistributionNotNamedArtistOrAestheticQuality":true});
  let cost=crate::cognition::engineering::resident_bytes(&json!(args))?.saturating_add(crate::cognition::engineering::resident_bytes(&original)?).saturating_mul(2);if resident.saturating_add(cost)>memory{continue;}resident+=cost;
  add(all,Claim{class:"source-comparative-visual-organization-style",atom:atom("source_comparative_visual_organization_style",args,false),role_ids:anchors.into_iter().collect(),relations:BTreeSet::new(),worlds:BTreeSet::new(),refs:source_refs(&row["actualOriginalSourceFactReferences"],all_roots),original:vec![original],counter:false,strength:9});
 }
 Ok(())
}
fn local_claims(scene:&Value,names:&BTreeMap<String,NamedRole>,roots:&BTreeSet<String>,all_roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,focus:&BTreeSet<String>,c:&AtomicBool)->Result<(),String>{
    for(id,n)in names{stopped(c)?;let o=&scene["occurrences"][id];let occurrence_refs=source_refs(&o["sourceFacts"],roots);if occurrence_refs.is_empty(){continue;}
        // A unit is a single source occurrence with a *set* of compatible
        // candidate names. Repeated names in separate boxes do not make
        // the participants identical. No role candidate is emitted as fact.
        if !n.candidates.is_empty(){
            let leading=n.candidates.iter().filter(|(_,r)|!r.worlds.is_empty()||r.local||r.qualified).map(|(p,_)|p.clone()).collect::<Vec<_>>();
            if !leading.is_empty(){let refs=dedup(n.candidates.values().flat_map(|r|r.source_facts.clone()).chain(occurrence_refs.clone()).collect());
                add(all,Claim{class:"conditional-source-participant",atom:atom("conditional_source_roles",vec![json!(id),json!(leading)],false),role_ids:BTreeSet::from([id.clone()]),relations:BTreeSet::new(),worlds:n.candidates.values().flat_map(|r|r.worlds.iter().cloned()).collect(),refs,original:vec![json!({"actualOriginalSourceOccurrenceId":id,"actualConditionalSourceRoleAlternatives":n.candidates.iter().map(|(v,r)|name_row(v,r)).collect::<Vec<_>>(),"actualUnknownRoleSourceInterpretationIds":n.unknown_worlds,"actualOriginalSourceProjectionScope":o["scope"],"actualOriginalSourceProjectedBounds":o["normalizedBounds"]})],counter:false,strength:if n.candidates.values().any(|r|r.qualified||r.local){6}else{3}});
            }
        }else if !n.exact_text.is_empty()||!n.read_text.is_empty(){let labels=n.exact_text.keys().chain(n.read_text.keys()).cloned().collect::<Vec<_>>();
            let refs=dedup(n.exact_text.values().chain(n.read_text.values()).flatten().cloned().chain(occurrence_refs.clone()).collect());
            add(all,Claim{class:"source-label",atom:atom("original_source_label",vec![json!(id),json!(labels)],false),role_ids:BTreeSet::from([id.clone()]),relations:BTreeSet::new(),worlds:BTreeSet::new(),refs,original:vec![json!({"actualOriginalSourceOccurrenceId":id,"actualExactSourceLabelCandidates":n.exact_text,"actualConditionalReadSourceLabelCandidates":n.read_text})],counter:false,strength:if focus.contains(id){5}else{2}});
        }
        for p in o["sourceAttributes"].as_array().is_some_and(|a|a.iter().any(|r|r["actualConditionalNativeSourceLearnedProperty"].is_object()||r["actualConditionalNativeSourceSignedPropertyEvidence"].is_object())).then(||crate::cognition::workspace::visual_context_graph::learned_source_property_atoms(o)).unwrap_or_default(){let a=&p["atom"];if a["predicate"].as_str().is_none_or(|x|!safe(x))||!supports(&p["sourceFacts"],all_roots){continue;}
            let mut ids=BTreeSet::new();ids_from(&a["arguments"],scene,roots,&mut ids);if ids!=BTreeSet::from([id.clone()]){continue;}
            add(all,Claim{class:"learned-source-property",atom:a.clone(),role_ids:ids,relations:BTreeSet::new(),worlds:BTreeSet::new(),refs:source_refs(&p["sourceFacts"],all_roots),original:vec![json!({"actualOriginalSourceOccurrenceId":id,"actualOriginalAcquiredSourcePropertyProofDigest":hash(&p),"actualOriginalLearnedPropertySourceFactReferences":p["sourceFacts"]})],counter:false,strength:7});
        }
        if let Some((colour,receipt))=member_colour(o){
            // A measured regional appearance is useful even when its role
            // is unresolved. The mask belongs to a source proposal, not
            // a confirmed physical object or material.
            add(all,Claim{class:"measured-source-appearance",atom:atom("source_member_colour",vec![json!(id),json!(colour)],false),role_ids:BTreeSet::from([id.clone()]),relations:BTreeSet::new(),worlds:BTreeSet::new(),refs:occurrence_refs.clone(),original:vec![receipt],counter:false,strength:if role_quality(n)>0{4}else{2}});
        }else if !text_occurrence(o)&&role_quality(n)==0{if let Some((colour,receipt))=rectangular_colour(o){add(all,Claim{class:"measured-source-rectangle-appearance",atom:atom("source_rectangle_colour",vec![json!(id),json!(colour)],false),role_ids:BTreeSet::from([id.clone()]),relations:BTreeSet::new(),worlds:BTreeSet::new(),refs:occurrence_refs.clone(),original:vec![receipt],counter:false,strength:2});}}
    }Ok(())
}

/// Quotient only the *recognized directed connection* graph into its actual
/// ordered paths, merges and branches. A visual link isn't evidence for
/// operational flow or causation, and no inferred direct edge is invented.
/// Unlike a pairwise layout inventory, this composes multiple grounded roles
/// into a statement about the complete depicted organization.
fn composed_paths(scene:&Value,names:&BTreeMap<String,NamedRole>,roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,c:&AtomicBool)->Result<(),String>{
    let mut outgoing=BTreeMap::<String,BTreeMap<String,BTreeSet<String>>>::new();let mut incoming=BTreeMap::<String,BTreeSet<String>>::new();
    for (rid,r) in scene["relations"].as_object().into_iter().flatten(){stopped(c)?;
        let Some(kind)=r["sourceRelation"].as_str()else{continue;};
        if r["relation"]!="sourceConnection"||measured_predicate(scene,r)!=Some("directed_source_connection")&&kind!="observed_arrow_shape_connection_hypothesis_not_causality"||!supports(&r["sourceFacts"],roots){continue;}
        let(Some(a),Some(b))=(r["from"].as_str(),r["to"].as_str())else{continue;};if a==b||!names.contains_key(a)||!names.contains_key(b)||scene["occurrences"][a]["scope"]!=scene["occurrences"][b]["scope"]{continue;}
        outgoing.entry(a.into()).or_default().entry(b.into()).or_default().insert(rid.clone());incoming.entry(b.into()).or_default().insert(a.into());
    }
    let strength=|nodes:&BTreeSet<String>|if nodes.iter().filter(|id|role_quality(&names[*id])>0).count()>=2{9}else{6};
    let mut record=|predicate:&str,participants:Vec<String>,relation_ids:BTreeSet<String>|{let roles=participants.iter().cloned().collect::<BTreeSet<_>>();if roles.len()<3||!relations_valid(&relation_ids,scene,roots){return;}
        let refs=dedup(relation_ids.iter().flat_map(|id|source_refs(&scene["relations"][id]["sourceFacts"],roots)).collect());
        let original=relation_ids.iter().map(|id|json!({"actualOriginalSourceRelationId":id,"actualOriginalDirectedSourceRelationDigest":hash(&scene["relations"][id]),"actualOriginalDirectedSourceEndpoints":[scene["relations"][id]["from"],scene["relations"][id]["to"]],"actualSourceRelationStatus":scene["relations"][id]["status"]})).collect();
        let weight=strength(&roles);add(all,Claim{class:"composed-source-organization",atom:atom(predicate,participants.into_iter().map(Value::String).collect(),false),role_ids:roles,relations:relation_ids,worlds:BTreeSet::new(),refs,original,counter:false,strength:weight});};
    for (start,edges) in &outgoing{stopped(c)?;
        if edges.len()>1{let mut participants=vec![start.clone()];participants.extend(edges.keys().cloned());let rels=edges.values().flatten().cloned().collect();record("depicted_directed_branch",participants,rels);}
        let parents=incoming.get(start).map_or(0,BTreeSet::len);if parents==1&&incoming[start].iter().next().is_some_and(|p|outgoing.get(p).is_some_and(|r|r.len()==1)){continue;}
        // Follow each actual outgoing arc up to the next branch, merge or
        // cycle. A long diagram is linear work, not a quadratic path dump.
        for (next,rels) in edges{let mut nodes=vec![start.clone(),next.clone()];let mut visited=BTreeSet::from([start.clone(),next.clone()]);let mut rels=rels.clone();let mut at=next;
            while incoming.get(at).is_some_and(|r|r.len()==1)&&outgoing.get(at).is_some_and(|r|r.len()==1){stopped(c)?;let Some((to,part))=outgoing[at].iter().next()else{break;};if !visited.insert(to.clone()){break;}rels.extend(part.iter().cloned());nodes.push(to.clone());at=to;}
            if nodes.len()>2{record("depicted_directed_sequence",nodes,rels);}
        }
    }
    for(end,parents)in &incoming{if parents.len()<2{continue;}let mut participants=vec![end.clone()];participants.extend(parents.iter().cloned());let relation_ids=parents.iter().flat_map(|id|outgoing[id][end].iter().cloned()).collect();record("depicted_directed_merge",participants,relation_ids);}
    Ok(())
}
/// Reconcile the independent measured *channels* of the original source
/// organization. A repeated grouping across geometry, appearance and native
/// feature organization is a scene-level structure, not an object detector.
/// Preserve disagreements instead of forcing an arbitrary object grouping.
fn visual_group_claims(scene:&Value,names:&BTreeMap<String,NamedRole>,roots:&BTreeSet<String>,all:&mut BTreeMap<String,Claim>,c:&AtomicBool)->Result<(),String>{
 let channel=|id:u64|match id{0=>"geometry",1=>"appearance",2=>"native source features",3=>"combined source organization",_=>"source organization"};
 for scope in scene["actualNativeVisualOrganization"]["actualOriginalSourceVisualOrganizationScopes"].as_array().into_iter().flatten(){stopped(c)?;
  let partitions=scope["actualCompetingVisualOrganizationPartitions"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  let mut groups=BTreeMap::<BTreeSet<String>,Vec<(u64,&Value)>>::new();for p in partitions{let Some(ch)=p["actualCompositionOrganizationChannel"].as_u64()else{continue;};if !supports(&p["actualOriginalSourceFactReferences"],roots){continue;}
   for g in p["actualSourceRegionGroups"].as_array().into_iter().flatten(){let ids=strings(g);if ids.len()<2||ids.iter().any(|id|!names.contains_key(id)||scene["occurrences"][id]["scope"]!=scope["actualOriginalSourceScope"]){continue;}groups.entry(ids).or_default().push((ch,p));}}
  for(ids,support)in groups{let channels=support.iter().map(|(ch,_)|*ch).collect::<BTreeSet<_>>();if channels.iter().filter(|c|**c<3).count()<2{continue;}
   let mut opposite=BTreeSet::<u64>::new();for p in partitions{let Some(ch)=p["actualCompositionOrganizationChannel"].as_u64()else{continue;};let present=p["actualSourceRegionGroups"].as_array().into_iter().flatten().map(strings).collect::<Vec<_>>();if present.iter().filter(|g|!g.is_disjoint(&ids)).count()>1{opposite.insert(ch);}}
   let refs=dedup(support.iter().flat_map(|(_,p)|source_refs(&p["actualOriginalSourceFactReferences"],roots)).collect());let relations=support.iter().flat_map(|(_,p)|strings(&p["actualMeasuredStructuralRelationsWithinCandidateGroups"])).collect::<BTreeSet<_>>();if !relations_valid(&relations,scene,roots){continue;}
   let rows=support.iter().map(|(ch,p)|json!({"actualOriginalGroupingChannel":channel(*ch),"actualOriginalGroupingReceiptDigest":hash(p),"actualOriginalSourceFactReferences":p["actualOriginalSourceFactReferences"]})).collect::<Vec<_>>();
   add(all,Claim{class:"source-visual-grouping",atom:atom("projected_visual_group",vec![json!(ids.iter().cloned().collect::<Vec<_>>()),json!(channels.iter().map(|v|channel(*v)).collect::<Vec<_>>()),json!(opposite.iter().map(|v|channel(*v)).collect::<Vec<_>>())],false),role_ids:ids,relations,worlds:BTreeSet::new(),refs,original:rows,counter:!opposite.is_empty(),strength:6});
  }
 }Ok(())
}
fn mention_atom(v:&Value,scene:&Value,names:&BTreeMap<String,NamedRole>,worlds:&BTreeSet<String>)->Option<String>{
    match v{Value::String(s)=>{if names.contains_key(s){Some(reference(scene,names,s,worlds))}else if safe(s){Some(surface_name(s))}else{None}},Value::Number(n)=>Some(n.to_string()),Value::Bool(b)=>Some(b.to_string()),Value::Array(a)=>a.iter().map(|x|mention_atom(x,scene,names,worlds)).collect::<Option<Vec<_>>>().map(|v|v.join(", ")),Value::Object(o)=>o.iter().map(|(k,x)|Some(format!("{}: {}",surface_name(k),mention_atom(x,scene,names,worlds)?))).collect::<Option<Vec<_>>>().map(|v|v.join("; ")),_=>None}
}
fn render_atom(a:&Value,scene:&Value,names:&BTreeMap<String,NamedRole>,worlds:&BTreeSet<String>)->Option<String>{
    let p=surface_name(a["predicate"].as_str()?);let args=a["arguments"].as_array()?.iter().map(|v|mention_atom(v,scene,names,worlds)).collect::<Option<Vec<_>>>()?;
    if args.is_empty(){return None;}
    let neg=a["negative"]==true;match (p.as_str(),args.as_slice()){
        ("instance of"|"type",[a,b])=>Some(format!("{a} is {}{b}",if neg{"not "}else{""})),
        ("has part",[a,b])=>Some(format!("{a} {} {b} as a part",if neg{"does not have"}else{"has"})),
        (_, [a,b])=>Some(format!("{}‘{p}’ between {a} and {b}",if neg{"not the relation "}else{"the relation "})),
        (_, [a])=>Some(format!("{a}: {}‘{p}’",if neg{"not "}else{""})),
        (_, _)=>Some(format!("{}‘{p}’ involving {}",if neg{"not "}else{""},args.join("; ")))
    }
}
fn render_claim(q:&Claim,scene:&Value,names:&BTreeMap<String,NamedRole>,worlds:&BTreeSet<String>,explain:bool)->Option<String>{
    // Use this claim's compatible interpretation identities; never resolve
    // a name using a different conditional world or an identical word
    // elsewhere in the source. Unknown names retain measured position.
    let world=if q.worlds.is_empty(){worlds}else{&q.worlds};let args=q.atom["arguments"].as_array()?;let first=args.first()?.as_str();
    let pos=first.map(|id|source_position(&scene["occurrences"][id]));let mut text=match q.class{
        "source-goal-conditioned-visual-organization"=>{let target=args.first()?.as_str()?;let name=reference(scene,names,target,world);let peers=args.get(1)?.as_array()?;let uncertain=args.get(2).and_then(Value::as_bool)==Some(true);let functional=args.get(3).and_then(Value::as_bool)==Some(true);let mut pieces=Vec::new();let mut decisive=false;for peer in peers{let other=reference(scene,names,peer["actualOtherOriginalSourceProjectionOccurrence"].as_str()?,world);let mut channels=Vec::new();for cue in peer["actualSourceRelativeVisualChannelComparisons"].as_array().into_iter().flatten(){let Some(channel)=cue[0].as_str()else{continue;};match cue[2].as_str(){Some("goal-role-stronger")=>{decisive=true;channels.push(format!("higher {}",channel.replace('-', " ")));},Some("other-role-stronger")=>{decisive=true;channels.push(format!("lower {}",channel.replace('-', " ")));},_=>{}}}if !channels.is_empty(){pieces.push(format!("{} relative to {other}",channels.into_iter().take(3).collect::<Vec<_>>().join(", ")));}if pieces.len()>=3{break;}}
            let scope=if uncertain{"For one plausible original goal reference, "}else{"For the original goal role, "};let purpose=if functional{"Its link to the current functional goal is supported by a separate native rule or source proof. "}else{""};if decisive{format!("{scope}{name} has {}. {purpose}These are measured source organization tradeoffs, not a prediction of human attention, taste or guaranteed function.",pieces.join("; "))}else{format!("{scope}{name}, the measured source visual emphasis intervals overlap other admitted roles. {purpose}The evidence does not establish a uniquely dominant visual role.")}},
        "source-comparative-visual-organization-style"=>{let ids=args.first()?.as_array()?;let[a,b]=ids.as_slice()else{return None;};let _=(a.as_str()?,b.as_str()?);let mut lines=Vec::new();let features=args.get(1)?.as_array()?;let mut ordered=features.iter().collect::<Vec<_>>();ordered.sort_by_key(|r|std::cmp::Reverse(r["actualOriginalMedianDifferenceInterval"].as_array().is_some_and(|a|a[0].as_f64().is_some_and(|x|x>0.)||a[1].as_f64().is_some_and(|x|x<0.))));for f in ordered{let Some(feature)=f["actualStyleFeature"].as_str()else{continue;};let (lo,hi)=(f["actualOriginalMedianDifferenceInterval"][0].as_f64()?,f["actualOriginalMedianDifferenceInterval"][1].as_f64()?);let phrase=feature.replace('-', " ");if lo>0.||hi<0.{lines.push(format!("{} is higher in the {} source",phrase,if lo>0.{"second"}else{"first"}));}else if let(Some(a),Some(b))=(f["actualConditionalAdmittedProjectionCohortDifferenceInterval"][0].as_f64(),f["actualConditionalAdmittedProjectionCohortDifferenceInterval"][1].as_f64()){if a>0.||b<0.{lines.push(format!("the admitted projected cohort suggests a higher {phrase} in the {} source, but projection identity remains unresolved",if a>0.{"second"}else{"first"}));}}if lines.len()>=3{break;}}let source_a=source_position(&scene["occurrences"][a.as_str()?]);let source_b=source_position(&scene["occurrences"][b.as_str()?]);if lines.is_empty(){format!("For the independent source views containing {source_a} and {source_b}, the measured visual organization/style distribution intervals overlap. Their style relationship is unresolved, rather than evidence for a named genre or identical design intent.")}else{format!("For the independent source views containing {source_a} and {source_b}, {}. This compares actual source organization distributions, not authorship, a named style, professional quality or universal taste.",lines.join("; "))}},
        "source-contextually-recognized-role"=>{let id=args.first()?.as_str()?;let label=args.get(1)?.as_str()?;let source=source_position(&scene["occurrences"][id]);let mut observed=BTreeSet::new();for witness in &q.original{for pair in witness["actualCompatibleCurrentConjunctionWitnesses"].as_array().into_iter().flatten(){for cue in pair["actualCurrentTypedPropertyOrRelationKeys"].as_array().into_iter().flatten(){if let Some(predicate)=cue["predicate"].as_str(){let mut phrase=surface_name(predicate);if let Some(v)=cue["literal"].as_str().filter(|v|!v.is_empty()){phrase.push(' ');phrase.push_str(v);}if cue["negative"]==true{phrase=format!("not {phrase}");}observed.insert(phrase);}}}}let evidence=observed.into_iter().take(4).collect::<Vec<_>>().join("; ");format!("The {source} has the conditional represented role ‘{label}’. Independently held source-role associations agree through the current evidence ({evidence}), rather than relying on a previously available local class label. This remains a source-grounded semantic role hypothesis, not a confirmed physical identity.")},
        "conditional-source-participant"=>{let id=first?;let n=&names[id];let (mut v,complete)=names_for(n,worlds);for(p,r)in &n.candidates{if (r.local||r.qualified)&&!v.contains(&p.as_str()){v.push(p.as_str());}}if v.is_empty(){return None;}
            let colour=member_colour(&scene["occurrences"][id]).map(|(a,_)|format!(" Predominantly {a} source pixels support its proposed extent.")).unwrap_or_default();
            if v.len()==1{format!("The {} is provisionally interpreted as ‘{}’.{}{}",pos?,v[0],colour,if complete{""}else{" Its identity is not yet resolved."})}
            else{format!("For the {}, the original source supports competing role readings: {}.{}",pos?,v.iter().take(4).copied().collect::<Vec<_>>().join(" / "),colour)}},
        "whole-source-contextual-concept"=>{let options=args.get(1)?.as_array()?.iter().filter_map(Value::as_str).collect::<Vec<_>>();if options.is_empty(){return None;}
            format!("Across the complete source view, the acquired contextual concept evidence favors {}{} over the separately inspected local crops. This is a provisional interpretation of the overall context, not a localized object class.",options.iter().take(3).map(|p|format!("‘{p}’")).collect::<Vec<_>>().join(" / "),if options.len()>3{" (other contextual readings remain)"}else{""})},
        "conditional-source-composite-role-label"=>{let id=args.first()?.as_str()?;let label=args.get(1)?.as_str()?;let source=source_position(&scene["occurrences"][id]);format!("The complete original framed reading unit identifies {source} provisionally as ‘{label}’. This names the represented role, not the physical object's class.")},
        "conditional-source-label-binding"=>format!("The original text reading ‘{}’ has a structurally corroborated attachment to the {}. This names a depicted source role, not a physical object class.",args.get(2)?.as_str()?,source_position(&scene["occurrences"][args.get(1)?.as_str()?])),
        "unresolved-source-label-binding"=>{let alternatives=args.get(2)?.as_array()?.iter().filter_map(|v|v.as_str().map(|id|source_position(&scene["occurrences"][id]))).take(4).collect::<Vec<_>>();format!("The original text reading ‘{}’ could attach to {}; the represented referent is not yet resolved.",args.get(1)?.as_str()?,alternatives.join(" or "))},
        "source-label"=>{let n=&names[first?];if !n.exact_text.is_empty(){format!("The {} bears the source label {}.",pos?,n.exact_text.keys().take(3).map(|s|format!("‘{s}’")).collect::<Vec<_>>().join(" / "))}else{format!("The {} has a provisional text reading {}.",pos?,n.read_text.keys().take(3).map(|s|format!("‘{s}’")).collect::<Vec<_>>().join(" / "))}},
        "measured-source-appearance"=>format!("The original foreground membership in the {} is predominantly {}.",pos?,args.get(1)?.as_str()?),
        "measured-source-rectangle-appearance"=>format!("The original sampled pixels in the {} are mostly {}; the object or background role is unresolved.",pos?,args.get(1)?.as_str()?),
        "composed-source-organization"=>{let roles=args.iter().map(|v|mention_atom(v,scene,names,world)).collect::<Option<Vec<_>>>()?;let first=roles.first()?;match q.predicate(){
            "depicted_directed_sequence"=>format!("The depicted connection sequence runs from {}. This is the represented path, not confirmed operational flow.",roles.join(" to ")),
            "depicted_directed_branch"=>format!("The depicted connection branches from {first} toward {}.",roles[1..].join(" and ")),
            "depicted_directed_merge"=>format!("The depicted connections from {} converge on {first}.",roles[1..].join(" and ")),_=>return None}},
        "source-hierarchical-context-unit"=>{let anchor=reference(scene,names,first?,world);let family=args.get(1)?.as_str()?;let ids=args.get(2)?.as_array()?;let child=ids.iter().filter_map(|v|v.as_str().map(|id|reference(scene,names,id,world))).take(4).collect::<Vec<_>>();if child.is_empty(){return None;}
            let intro=match family{"projected-enclosure"=>"The source projection encloses","depicted-part"=>"A retained native interpretation presents these parts within","event-context"=>"The original event/source context groups these participant observations within",_=>"The represented source structure groups these members within"};format!("{intro} {anchor}: {}{}.",child.join(", "),if child.len()<ids.len(){", and other retained members"}else{""})},
        "hierarchical-source-context-relation"=>{let a=args.first()?.as_str()?;let x=args.get(1)?.as_str()?;let pred=args.get(2)?.as_str()?;let y=args.get(3)?.as_str()?;let b=args.get(4)?.as_str()?;let context_a=reference(scene,names,a,world);let context_b=reference(scene,names,b,world);let first=reference(scene,names,x,world);let second=reference(scene,names,y,world);let relation=surface_name(pred.strip_prefix("undirected_visual_relation_candidate_").unwrap_or(pred));
            if pred=="source_guarded_audio_visual_overlap"{format!("The original visual context {context_a}, through {first}, overlaps the separately observed acoustic context {context_b}, through {second}, under the same guarded original presentation clock. This does not identify a sound-producing object, a physical action or a cause.")}
            else if pred=="source_document_attributed_event_context"{format!("The original context {context_a} and the independently attributed document context {context_b} are connected through {first} and {second}. The attributed document statement is not direct confirmation of the observed event.")}
            else if a==b{format!("Within {context_a}, the source supports a {}relationship ‘{relation}’ between {first} and {second}. This is the relationship of the represented participants, not of the entire context to itself.",if q.atom["negative"]==true{"negative "}else{"conditional "})}
            else{format!("The represented contexts {context_a} and {context_b} relate through specific source participants: {first} and {second}, with {}‘{relation}’. The hierarchy supports this indirect context linkage, not a direct physical relationship or causal flow.",if q.atom["negative"]==true{"the negative relation "}else{"the conditional relation "})}},
        "source-unlocalized-observation-context"=>{let label=args.get(1)?.as_str()?;let authority=args.get(2)?.as_str()?;format!("Separate original-source {} supports the contextual interpretation ‘{label}’. It is not independently localized to a particular projected object.",if authority.contains("ocr")||authority.contains("text")||authority.contains("speech"){"text/recognition evidence"}else{"context evidence"})},
        "source-unlocalized-event-context"=>{let kind=args.get(1)?.as_str()?;let v=args.get(2)?.as_array()?;let a=v.first()?.as_u64()?;let b=v.get(1)?.as_u64()?;format!("The source records a provisional ‘{}’ event across original samples {a}–{b}; this preserves observed event context without inferring an exact physical action or participant identity.",surface_name(kind))},
        "source-topological-articulation-role"=>{let id=args.first()?.as_str()?;let family=args.get(1)?.as_str()?;let n=args.get(2)?.as_u64()?;let peers=args.get(3)?.as_array()?.iter().filter_map(Value::as_str).map(|id|reference(scene,names,id,world)).take(4).collect::<Vec<_>>();let source_role=reference(scene,names,id,world);let network=if family=="original-depicted-connections"{"depicted connection network"}else{"source proposition network"};format!("{source_role} occupies a linking position in the {network}: removing only that role from the admitted graph separates {n} distinct groups, represented by {}. This explains its structural relevance, not a physical cause or action.",peers.join(", "))},
        "source-topological-directed-cycle"=>{let roles=args.first()?.as_array()?.iter().filter_map(Value::as_str).map(|id|reference(scene,names,id,world)).take(4).collect::<Vec<_>>();if roles.len()<2{return None;}format!("The observed directed connections form a mutually reachable group around {}. These source-level paths include a directed cycle; the drawing does not itself establish a physical feedback mechanism.",roles.join(", "))},
        "source-topological-connected-component"=>{let family=args.first()?.as_str()?;let ids=args.get(1)?.as_array()?;let roles=ids.iter().filter_map(Value::as_str).map(|id|reference(scene,names,id,world)).take(4).collect::<Vec<_>>();if roles.len()<2{return None;}format!("The source {} connects {}{} through admitted relationships, forming one connected group.",if family=="original-depicted-connections"{"drawing"}else{"propositions"},roles.join(", "),if roles.len()<ids.len(){", and other retained roles"}else{""})},
        "source-hierarchical-context-recurrence"=>{let parents=args.get(1)?.as_array()?;let[a,b]=parents.as_slice()else{return None;};let a=reference(scene,names,a.as_str()?,world);let b=reference(scene,names,b.as_str()?,world);let members=args.get(2)?.as_array()?;let pieces=members.iter().filter_map(| pair|{let[x,y]=pair.as_array()?.as_slice()else{return None;};Some(format!("{} / {}",reference(scene,names,x.as_str()?,world),reference(scene,names,y.as_str()?,world)))}).take(4).collect::<Vec<_>>();if pieces.len()<2{return None;}let qualification=if q.original.iter().any(|r|r["actualCurrentRoleCorrespondenceOpposesContextReuse"]==true){"Independent current role evidence opposes identifying these contexts."}else if !q.counter&&q.original.iter().all(|r|r["actualConditionalUniqueStructuralContextAnalogue"]==true){"This supports a conditional structural correspondence of the represented contexts."}else{"Other context assignments remain possible."};format!("The source contexts {a} and {b} correspond through distinct repeatedly observed member roles: {}. {qualification} The physical identity of the contexts and complete membership remain unresolved.",pieces.join("; "))},
        "hierarchical-source-multirole-relation"=>{let pred=args.first()?.as_str()?;let subjects=args.get(1)?.as_array()?;let role_contexts=args.get(2)?.as_array()?;if subjects.len()!=role_contexts.len(){return None;}let mut pieces=Vec::new();for (subject,contexts) in subjects.iter().zip(role_contexts){let subject=subject.as_str()?;let label=reference(scene,names,subject,world);let choices=contexts.as_array()?.iter().filter_map(Value::as_str).map(|id|reference(scene,names,id,world)).collect::<Vec<_>>();if choices.is_empty(){pieces.push(label);}else{pieces.push(format!("{label} within {}{}",choices.iter().take(3).cloned().collect::<Vec<_>>().join(" or "),if choices.len()>3{" (with additional source context alternatives)"}else{""}));}}
            let relation=surface_name(pred);format!("{}The same source-supported interaction ‘{relation}’ spans distinct represented participants and their contexts: {}. These are source-localized role and context paths, not confirmation of a direct physical interaction between the contexts.",if q.atom["negative"]==true{"The source attributes a negative relation. "}else{""},pieces.join("; "))},
        "source-visual-grouping"=>{let ids=args.first()?.as_array()?;let labels=ids.iter().filter_map(|v|v.as_str().map(|id|reference(scene,names,id,world))).take(4).collect::<Vec<_>>();if labels.len()<2{return None;}
            let good=args.get(1)?.as_array()?.iter().filter_map(Value::as_str).collect::<Vec<_>>();let bad=args.get(2)?.as_array()?.iter().filter_map(Value::as_str).collect::<Vec<_>>();
            format!("{}{} form a visual grouping under {}.{} This does not establish a shared physical identity.",labels.join(", "),if ids.len()>labels.len(){" and other source regions"}else{""},good.join(" and "),if bad.is_empty(){String::new()}else{format!(" The {} analysis instead separates them.",bad.join(" and "))})},
        "source-event-frame"=>{let p=surface_name(first?);let roles=args.get(1)?.as_array()?.iter().filter_map(|r|Some(format!("{}: {}{}",surface_name(r["role"].as_str()?),if r["negative"]==true{"not "}else{""},reference(scene,names,r["occurrence"].as_str()?,world)))).collect::<Vec<_>>();if roles.is_empty(){return None;}let mut line=format!("A source-conditioned event reading is {}‘{p}’, with {}.",if q.atom["negative"]==true{"not "}else{""},roles.join("; "));if q.original.iter().any(|r|r["actualOriginalEventFrameArgumentPremiseInventoryDelivered"]==false){line.push_str(" Additional original participant evidence was not delivered; this is a partial frame.");}if q.original.iter().any(|r|r["actualCompetingOriginalSourceEventFrameProofRouteIds"].as_array().is_some_and(|v|v.len()>1)){line.push_str(" Separate event interpretations retain their own participant assignments.");}line},
        "source-observed-relational-role-path"=>{let predicates=args.get(1)?.as_array()?;let ids=args.get(2)?.as_array()?;if predicates.len()!=2||ids.len()!=3{return None;}let a=reference(scene,names,ids[0].as_str()?,world);let center=reference(scene,names,ids[1].as_str()?,world);let b=reference(scene,names,ids[2].as_str()?,world);
          let p=predicates[0].as_str()?;let z=predicates[1].as_str()?;let surface=|p:&str,x:&str,y:&str|crate::cognition::workspace::visual_context_graph::source_observation_relation_semantics::describe(p,x,y).unwrap_or_else(||format!("{x} and {y} have the represented ‘{}’ relationship",surface_name(p.trim_start_matches("source_"))));format!("The observed structure links {a} through {center} to {b}: {}; {}. This identifies the represented role of the intermediate source participant, not a direct physical interaction or cause.",surface(p,&a,&center),surface(z,&center,&b))},
        "native-observer-relative-source-relation"=>{let a=reference(scene,names,args.first()?.as_str()?,world);let b=reference(scene,names,args.get(1)?.as_str()?,world);let body=crate::cognition::workspace::visual_context_graph::source_observation_relation_semantics::describe(q.predicate(),&a,&b)?;format!("Original source evidence supports {body}. This is a relative visible/source relationship, not proof of physical identity or cause.")},
        "source-antecedent-only-predicted-response"=>{let role=reference(scene,names,args.first()?.as_str()?,world);let expected=args.get(1)?.as_array()?.iter().filter_map(Value::as_str).map(surface_name).collect::<Vec<_>>();let horizon=args.get(2)?.as_array()?;let a=horizon.first()?.as_u64()?;let b=horizon.get(1)?.as_u64()?;if expected.is_empty(){return None;}format!("Using only original observations through sample {a}, independently retained source patterns conditionally suggest {} for {role} by source sample {b}. No later response was observed within that source horizon; this is a projected observation prediction, not a verified physical event or cause.",expected.join(" or "))},
        "source-linked-role-motion-visibility"=>{let before=args.first()?.as_array()?.iter().filter_map(Value::as_str).map(|id|reference(scene,names,id,world)).collect::<Vec<_>>();let after=args.get(1)?.as_array()?.iter().filter_map(Value::as_str).map(|id|reference(scene,names,id,world)).collect::<Vec<_>>();let ord=args.get(2)?.as_array()?;let a=ord.first()?.as_u64()?;let b=ord.get(1)?.as_u64()?;let gaps=args.get(3)?.as_array()?;let covers=args.get(4)?.as_array()?;let models=args.get(5)?.as_array()?;let flags=args.get(6)?.as_array()?;
            let mut pieces=vec![format!("Original sampled views {a} and {b} conditionally reobserve the corresponding role: {} and {}",before.join(" / "),after.join(" / "))];
            if flags.first()==Some(&Value::Bool(true)){pieces.push("the projected center changed beyond its localization guards".into());}
            if !gaps.is_empty(){pieces.push(format!("no distinct role track was admitted at source sample(s) {}",gaps.iter().filter_map(Value::as_u64).map(|n|n.to_string()).collect::<Vec<_>>().join(", ")));}else if flags.get(4)==Some(&Value::Bool(true)){pieces.push("intervening visibility is unresolved".into());}
            let cover_lines=covers.iter().filter_map(|x|Some(format!("{} at sample {}",reference(scene,names,x[0].as_str()?,world),x[1].as_u64()?))).collect::<BTreeSet<_>>();if !cover_lines.is_empty(){pieces.push(format!("the separately observed foreground candidate(s) {} intersect the supported predicted role envelope, so obstruction is possible",cover_lines.into_iter().collect::<Vec<_>>().join(" or ")));}
            let fits=models.iter().filter_map(|x|Some(format!("{}: {}",surface_name(x[0].as_str()?),if x[1].as_bool()?{"compatible"}else{"opposed by the later observation"}))).collect::<Vec<_>>();if !fits.is_empty(){pieces.push(format!("independently held prior motion models: {}",fits.join(", ")));}
            if flags.get(1)==Some(&Value::Bool(true)){pieces.push("retained independently supported shared image-plane registration cannot explain the entire projected shift".into());}else if flags.get(2)==Some(&Value::Bool(true)){pieces.push("shared image-plane registration remains an alternative explanation".into());}
            if flags.get(3)!=Some(&Value::Bool(true)){pieces.push("intervening coverage was not fully resolved within the available source search".into());}
            format!("{}. The linked evidence does not establish physical identity, disappearance, occlusion, hidden motion or cause.",pieces.join("; "))},
        "source-multirole-configuration-transition"=>{let states=args.get(1)?.as_array()?;let ord=args.get(2)?.as_array()?;let (a,b)=(ord.first()?.as_u64()?,ord.get(1)?.as_u64()?);let mut pieces=Vec::new();let mut ordered=states.iter().collect::<Vec<_>>();ordered.sort_by_key(|r|std::cmp::Reverse(r[3]!=r[4]));
            for st in ordered.iter().take(3){let pred=surface_name(st[0].as_str()?).replace('-', " ");let ids=st[1].as_array()?;let roles=ids.iter().filter_map(Value::as_str).map(|id|reference(scene,names,id,world)).collect::<Vec<_>>().join(" and ");let before=surface_name(st[3].as_str()?).replace('-', " ");let after=surface_name(st[4].as_str()?).replace('-', " ");if st[3]!=st[4]{pieces.push(format!("{roles}: {pred} changes from {before} to {after}"));}else{pieces.push(format!("{roles}: {pred} remains {before}"));}}
            if pieces.is_empty(){return None;}format!("Across original recording samples {a}–{b}, the depicted roles change together in a connected configuration: {}{}. The linked observations share one conditional source-role correspondence; they do not prove physical identity, common cause or intent.",pieces.join("; "),if ordered.len()>pieces.len(){" (other linked states are retained)"}else{""})},
        "source-temporal-role-state-comparison"=>{let pred=surface_name(args.first()?.as_str()?).replace('-', " ");let old=args.get(1)?.as_array()?.iter().filter_map(Value::as_str).map(|id|reference(scene,names,id,world)).collect::<Vec<_>>().join(" and ");let new=args.get(2)?.as_array()?.iter().filter_map(Value::as_str).map(|id|reference(scene,names,id,world)).collect::<Vec<_>>().join(" and ");let before=args.get(3)?.as_array()?.iter().filter_map(Value::as_str).map(|v|surface_name(v).replace('-', " ")).collect::<Vec<_>>().join(" or ");let after=args.get(4)?.as_array()?.iter().filter_map(Value::as_str).map(|v|surface_name(v).replace('-', " ")).collect::<Vec<_>>().join(" or ");
            let order=args.get(5)?.as_array().and_then(|v|Some((v.first()?.as_u64()?,v.get(1)?.as_u64()?)));if let Some((a,b))=order{format!("In original sample {a}, {old} have the represented {pred} state ‘{before}’; in sample {b}, the conditionally corresponding {new} have ‘{after}’. This is the ordered difference in source evidence, with physical identity and cause unresolved.")}else{format!("The source depictions of {old} and the conditionally corresponding {new} carry different or competing {pred} readings (‘{before}’ / ‘{after}’). A unique original sample order or physical change is not established by this comparison.")}},
        "measured-source-relation"|"conditional-source-structure"=>{let a=reference(scene,names,args.first()?.as_str()?,world);let b=reference(scene,names,args.get(1)?.as_str()?,world);let relation=match q.predicate(){"directed_source_connection"=>format!("a depicted directed connection from {a} to {b}"),"source_connection"=>format!("a depicted connection between {a} and {b}"),"depicted_part_relation"=>format!("a depicted part relationship between {a} and {b}"),"projected_contains"=>format!("{a} enclosing {b} in the image plane"),"projected_left_of"=>format!("{a} left of {b} in the image plane"),"projected_above"=>format!("{a} above {b} in the image plane"),"projected_overlaps"=>format!("{a} overlapping {b} in the image plane"),"source_earlier_than"=>format!("{a} earlier than {b} on the source timeline"),_=>return None};format!("{} {relation}.",if q.class=="conditional-source-structure"{"The depicted structure suggests"}else{"The original source shows"})},
        class=>{let body=if q.predicate()=="source_interaction_context"{let a=reference(scene,names,args.first()?.as_str()?,world);let center=reference(scene,names,args.get(1)?.as_str()?,world);let b=reference(scene,names,args.get(2)?.as_str()?,world);let motifs=args.get(3)?.as_array()?.iter().filter_map(Value::as_str).map(surface_name).collect::<Vec<_>>();if motifs.len()!=2{return None;}format!("a ‘{}’ interaction context linking {a} and {b} through {center}, with the source-derived relations ‘{}’ and ‘{}’ respectively",args.get(4)?.as_str()?,motifs[0],motifs[1])}else if let Some(connector)=q.predicate().strip_prefix("undirected_visual_relation_candidate_"){format!("an unresolved-direction ‘{}’ interaction between {} and {}",surface_name(connector),reference(scene,names,args.first()?.as_str()?,world),reference(scene,names,args.get(1)?.as_str()?,world))}else{render_atom(&q.atom,scene,names,world)?};let intro=match class{
            "attributed-source-semantic-relation"=>"The source attributes",
            "joint-conditional-source-semantic-relation"=>"One coherent source-supported interpretation is",
            "unresolved-source-semantic-alternative"=>"A source-derived but unresolved possibility is",
            "acquired-native-source-inference"=>"Conditional on the source reading, independently acquired knowledge supports",
            "source-structural-inference"=>"The admitted source structure conditionally supports",
            "native-goal-bound-observed-source-premise"=>"The original source directly supports the conditional reading",
            "native-goal-bound-schema-prediction"=>"An independent cross-source analogy, conditional on the observed anchor, suggests but does not establish",
            "native-goal-bound-composed-source-prediction"=>"An independently acquired source relation composition, conditional on its jointly selected source premises, suggests but does not establish",
            "learned-source-property"=>"An independently acquired source-property model conditionally supports",
            _=>return None};let mut t=format!("{intro} {body}.");
            if explain&&class=="acquired-native-source-inference"{let premises=q.original.iter().filter_map(|p|render_atom(&p["actualOriginalPremiseAtom"],scene,names,world)).filter(|v|v!=&body).take(2).collect::<Vec<_>>();if !premises.is_empty(){t.push_str(&format!(" This inference uses {}.",premises.join("; ")));}}
            t}
    };if q.counter{text.push_str(" Opposing source evidence or a conflicting reading remains.");}Some(text)
}

/// Reuse the native multilingual semantic replay rather than translating
/// a guessed English caption. Supply only role names compatible with the
/// *same* original source world; a still-unresolved participant cannot be
/// filled in by language realization. Generic epistemic framing is local
/// discourse, while the actual predicate/argument proposition is generated
/// by the native structural language machinery and retains its exact atom.
fn qualified_native_claim(s:&Interaction,q:&Claim,names:&BTreeMap<String,NamedRole>,worlds:&BTreeSet<String>,grant:&Value,remaining:&mut u64,c:&AtomicBool)->Result<Option<(String,Value)>,String>{
 if !matches!(s.language.as_str(),"fr"|"de"|"ja")||*remaining<256||!matches!(q.class,"attributed-source-semantic-relation"|"joint-conditional-source-semantic-relation"|"unresolved-source-semantic-alternative"|"acquired-native-source-inference"|"learned-source-property")||q.predicate().starts_with("source_")||q.predicate().starts_with("undirected_visual_")||matches!(q.predicate(),"instance_of"|"type"){return Ok(None);}
 let world=if q.worlds.is_empty(){worlds}else{&q.worlds};let mut atom=q.atom.clone();let Some(args)=atom["arguments"].as_array_mut()else{return Ok(None);};let mut bindings=Vec::new();let mut bound=BTreeSet::new();
 for v in args{let Some(id)=v.as_str()else{continue;};let Some(n)=names.get(id)else{continue;};let candidates=names_for(n,world);let label=if n.exact_text.len()==1{n.exact_text.keys().next().map(String::as_str)}else if candidates.0.len()==1&&candidates.1{Some(candidates.0[0])}else{None};let Some(label)=label else{return Ok(None);};bound.insert(id.to_owned());bindings.push(json!({"actualOriginalSourceOccurrenceId":id,"actualCompatibleSourceInterpretationIds":world,"actualNativeSourceRoleLiteral":label}));*v=json!(label);}
 if bindings.is_empty()||bound!=q.role_ids{return Ok(None);}let amount=(*remaining).min(600);*remaining-=amount;let mut local=grant.clone();local["work"]=json!(amount);
 let result=match crate::cognition::workspace::dialogue::realize_document_conclusion(s,&atom,&local,c){Ok(Some(v))if !v.trim().is_empty()=>v,Err(e)if e.starts_with("E_CANCELLED:")=>return Err(e),_=>return Ok(None)};
 let (intro,counter,end)=match s.language.as_str(){"fr"=>("Selon cette lecture conditionnelle de la source, "," Une interprétation opposée reste possible.","."),"de"=>("Unter dieser bedingten Lesart der Quelle: "," Eine widersprechende Deutung bleibt möglich.","."),"ja"=>("元の資料に基づく暫定的な解釈では、"," 反対の解釈も残っています。","。"),_=>return Ok(None)};
 let text=format!("{intro}{}{end}{}",result.trim_end_matches(['.','。',' ',';']),if q.counter{counter}else{""});
 Ok(Some((text,json!({"actualOriginalSourceSemanticAtom":q.atom,"actualOriginalNativeRealizationAtom":atom,"actualSourceParticipantLanguageBindings":bindings,"actualNativeExactSemanticReplayTargetLanguage":s.language,"actualNativeRealizedSourcePredicateAndArguments":result,"actualEpistemicQualificationRetained":true,"actualCompleteSourceExplanationTranslationEstablished":false}))))
}
fn near(a:&Value,b:&Value)->bool{
    if a["scope"]!=b["scope"]{return false;}let(Some(x),Some(y))=(coord(a),coord(b))else{return false;};let inter=(x[2].min(y[2])-x[0].max(y[0])).max(0.)*(x[3].min(y[3])-x[1].max(y[1])).max(0.);
    let union=area(x)+area(y)-inter;union>0.&&inter/union>=0.9
}
fn same_source_projection(a:&Value,b:&Value)->bool{a["scope"]==b["scope"]&&a["scope"]["kind"]=="raster"&&coord(a).is_some()&&coord(a)==coord(b)&&text_occurrence(a)==text_occurrence(b)}
fn redundant_local(q:&Claim,prior:&[&Claim],scene:&Value)->bool{
    if matches!(q.class,"measured-source-relation"|"composed-source-organization"){
      if q.role_ids.len()<2{return false;}
      let args=q.atom["arguments"].as_array().map(Vec::as_slice).unwrap_or(&[]);return prior.iter().any(|x|x.class==q.class&&x.predicate()==q.predicate()&&x.atom["negative"]==q.atom["negative"]&&x.atom["arguments"].as_array().is_some_and(|other|other.len()==args.len()&&other.iter().zip(args).all(|(a,b)|a==b||a.as_str().zip(b.as_str()).is_some_and(|(a,b)|scene["occurrences"][a].is_object()&&scene["occurrences"][b].is_object()&&same_source_projection(&scene["occurrences"][a],&scene["occurrences"][b])))));
    }
    if !matches!(q.class,"conditional-source-participant"|"source-label"|"measured-source-appearance"|"measured-source-rectangle-appearance"){return false;}let Some(id)=q.role_ids.first()else{return false;};
    prior.iter().any(|x|x.class==q.class&&x.atom["arguments"][1]==q.atom["arguments"][1]&&x.role_ids.first().is_some_and(|r|near(&scene["occurrences"][r],&scene["occurrences"][id])))
}
fn native_goal_hits(q:&Claim,cl:&Clause)->usize{
    if q.class=="source-event-frame"{
        let direct=q.original.iter().flat_map(|r|r["actualOriginalEventGoalArgumentMatches"].as_array().into_iter().flatten()).filter(|r|r["actualOriginalNativeGoalClauseWitness"]["actualOriginalNativeGoalClauseSpan"]==json!([cl.start,cl.end])&&r["actualNativeGoalPredicateArityMatch"]==true&&r["actualIncompatibleNativeArgumentCount"]==0&&r["actualCurrentGoalProofPriority"].as_u64().unwrap_or(0)>=100).count();
        let context=q.original.iter().flat_map(|r|r["actualOriginalEventContextGoalClauseWitnesses"].as_array().into_iter().flatten()).any(|r|r["actualOriginalEventContextGoalClauseSpan"]==json!([cl.start,cl.end]));
        if direct>0{return direct.saturating_add(2);}if context{return 1;}
    }
    let exact=q.original.iter().flat_map(|r|r["actualOriginalNativeGoalExactStructuralMatches"].as_array().into_iter().flatten()).filter(|r|r["actualOriginalNativeGoalClauseWitness"]["actualOriginalNativeGoalClauseSpan"]==json!([cl.start,cl.end])).count();if exact>0{return exact.saturating_add(2);}let predicate=normalized(q.predicate());let motion=q.class=="source-linked-role-motion-visibility";if q.class=="source-antecedent-only-predicted-response"&&cl.qualified.contains_key(&Need::Consequence){return 3;}let families=if matches!(q.class,"source-temporal-role-state-comparison"|"source-hierarchical-context-recurrence"){q.atom["arguments"][0].as_str().into_iter().collect::<Vec<_>>()}else if q.class=="source-multirole-configuration-transition"{q.atom["arguments"][1].as_array().into_iter().flatten().filter_map(|r|r[0].as_str()).collect()}else{vec![]};let contained=families.iter().flat_map(|v|std::iter::once(normalized(v)).chain(crate::cognition::workspace::visual_context_graph::source_observation_relation_semantics::state_predicates(v).iter().map(|p|normalized(p)))).collect::<BTreeSet<_>>();cl.native["atoms"].as_array().into_iter().flatten().filter(|a|a["predicate"].as_str().is_some_and(|v|{let v=normalized(v);v==predicate||contained.contains(&v)||motion&&matches!(v.as_str(),"source original role reobservation with unresolved visibility"|"source original guarded role projected center change"|"source original role projected motion model compatible"|"source original role shared registration inadequate"|"source original role shared registration compatible"|"source original role possible projected foreground cover")})).count()+usize::from(matches!(q.class,"source-temporal-role-state-comparison"|"source-multirole-configuration-transition"|"source-hierarchical-context-recurrence"|"source-comparative-visual-organization-style"|"source-goal-conditioned-visual-organization")&&cl.qualified.contains_key(&Need::Compare))
}
fn coverage_score(q:&Claim,cl:&Clause,scene:&Value,names:&BTreeMap<String,NamedRole>,focus:&BTreeSet<String>,relevant:&BTreeSet<String>,covered:&BTreeSet<String>,classes:&BTreeSet<&str>,scopes:&BTreeSet<String>)->(usize,usize,usize,usize,usize){
    let goal=native_goal_hits(q,cl);let matches=q.role_ids.intersection(focus).count();let linked=q.role_ids.intersection(relevant).count();let fresh=q.role_ids.difference(covered).count();
    let role=q.role_ids.iter().map(|r|role_quality(&names[r])as usize).max().unwrap_or(0);let diverse=q.role_ids.iter().any(|r|!scopes.contains(&scope(&scene["occurrences"][r])));
    (goal,usize::from(matches>0)*4+usize::from(linked>0),q.strength as usize+usize::from(!classes.contains(q.class))*3+usize::from(diverse)*2+fresh.min(3)+usize::from(role>=3)*2,usize::from(!q.counter),q.role_ids.len().min(5))
}
/// Generate a small ordered explanation graph for the exact original
/// clause. The old component explorer remains the fallback if no source
/// claims can be represented. Exact questions/quantifiers retain their
/// separate native bindings and proof obligations in the caller.
pub(super) fn answer(s:&Interaction,scene:&Value,cl:&Clause,roots:&BTreeSet<String>,all_roots:&BTreeSet<String>,focus:&BTreeSet<String>,relevant:&BTreeSet<String>,grant:&Value,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
    let (names,worlds)=name_index(scene,roots,all_roots,c)?;if names.is_empty(){return Ok(None);}
    let mut all=BTreeMap::<String,Claim>::new();
    event_claims(scene,roots,all_roots,&mut all,c)?;direct_goal_claims(scene,cl,roots,all_roots,&mut all,c)?;semantic_claims(scene,&names,roots,&mut all,c)?;infer_claims(scene,roots,all_roots,&mut all,c)?;
    composed_paths(scene,&names,roots,&mut all,c)?;visual_group_claims(scene,&names,roots,&mut all,c)?;hierarchical_claims(scene,&names,roots,&mut all,c)?;topology_claims(scene,&names,roots,&mut all,c)?;unlocalized_context_claims(scene,&names,roots,&mut all,c)?;contextual_claims(scene,&names,roots,&mut all,c)?;attachment_claims(scene,&names,roots,&mut all,c)?;local_claims(scene,&names,roots,all_roots,&mut all,focus,c)?;compositional_role_claims(scene,&names,all_roots,&mut all,grant,c)?;goal_organization_claims(scene,cl,&names,roots,all_roots,&mut all,focus,grant,c)?;relation_claims(scene,&names,roots,&mut all,focus,c)?;observer_relation_claims(scene,&names,roots,&mut all,c)?;trajectory_claims(scene,&names,roots,&mut all,grant,c)?;anticipated_response_claims(scene,&names,roots,all_roots,&mut all,c)?;observed_role_context_claims(scene,&names,roots,&mut all,focus,grant,c)?;
    // The occurrence lexicon contains actual admissible role/region
    // observations. A proof mentioning only an original prose statement
    // may remain in the canonical scene but cannot masquerade as a visual
    // participant or dereference a name absent from this projection.
    all.retain(|_,q|q.role_ids.iter().all(|id|names.contains_key(id)));
    if all.is_empty(){return Ok(None);}
    // Record actual conflicting polarity independently of scalar ranking.
    // Different worlds are competing readings, not votes that cancel.
    let opposing=all.values().filter_map(|x|all.get(&x.opposite_key()).filter(|y|x.worlds.is_empty()||y.worlds.is_empty()||!x.worlds.is_disjoint(&y.worlds)).map(|_|x.key())).collect::<BTreeSet<_>>();
    for id in opposing{if let Some(x)=all.get_mut(&id){x.counter=true;}}
    let mut selected=Vec::<&Claim>::new();let mut claims=Vec::new();let mut used=BTreeSet::new();let mut covered=BTreeSet::new();let mut selected_rel=BTreeSet::new();let mut classes=BTreeSet::new();let mut scopes=BTreeSet::new();let mut text=Vec::<String>::new();let mut chars=0usize;let mut bytes=0u64;
    // Work is spent on selecting distinct supported meaning, not re-cloning
    // all original occurrence bodies for every connected component.
    let mut work=grant["work"].as_u64().unwrap_or(10000)/6;let mut native_surface_work=grant["work"].as_u64().unwrap_or(10000)/8;let mut native_surface_count=0usize;let mem=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;
    let char_budget=(cl.text.chars().count().saturating_mul(9).max(900)).min((mem/1024).max(256)as usize);
    let explain=cl.qualified.contains_key(&Need::Semantics)||cl.qualified.contains_key(&Need::Consequence);
    // An explicitly referred source participant must not be replaced by
    // another region just because the model assigns the same noun to it.
    let mut frontier=all.values().filter(|q|matches!(q.class,"native-goal-bound-observed-source-premise"|"native-goal-bound-schema-prediction"|"native-goal-bound-composed-source-prediction")||focus.is_empty()||!q.role_ids.is_disjoint(focus)||!q.role_ids.is_disjoint(relevant)||matches!(q.class,"whole-source-contextual-concept"|"source-unlocalized-observation-context"|"source-unlocalized-event-context")&&q.role_ids.iter().any(|id|focus.iter().any(|r|scene["occurrences"][id]["scope"]==scene["occurrences"][r]["scope"]||scene["occurrences"][id]["sourceRoot"]==scene["occurrences"][r]["sourceRoot"]))).collect::<Vec<_>>();
    let capacity=usize::try_from((work/6).max(1)).unwrap_or(usize::MAX);if frontier.len()>capacity{frontier.sort_by_key(|q|std::cmp::Reverse(coverage_score(q,cl,scene,&names,focus,relevant,&covered,&classes,&scopes)));frontier.truncate(capacity);}
    while !frontier.is_empty()&&work>0&&chars<char_budget{stopped(c)?;
        let charge=frontier.len()as u64;if charge>work{break;}work-=charge;
        let Some((i,_))=frontier.iter().enumerate().max_by_key(|(_,q)|coverage_score(q,cl,scene,&names,focus,relevant,&covered,&classes,&scopes))else{break;};
        let q=frontier.swap_remove(i);if used.contains(&q.key())||redundant_local(q,&selected,scene){continue;}
        if matches!(q.class,"measured-source-relation"|"measured-source-appearance"|"measured-source-rectangle-appearance"|"source-label")&&q.role_ids.is_subset(&covered)&&classes.contains(q.class)&&native_goal_hits(q,cl)==0{continue;}
        let Some(mut line)=render_claim(q,scene,&names,&worlds,explain)else{continue;};let mut receipt=q.receipt();
        let protected_frame_qualification=q.class=="source-event-frame"&&q.original.iter().any(|r|r["actualOriginalEventFrameArgumentPremiseInventoryDelivered"]==false||r["actualCompetingOriginalSourceEventFrameProofRouteIds"].as_array().is_some_and(|v|v.len()>1));
        if !protected_frame_qualification{if let Some((native,proof))=qualified_native_claim(s,q,&names,&worlds,grant,&mut native_surface_work,c)?{line=native;receipt["actualSourceQualifiedNativeLanguageRealization"]=proof;}}
        let length=line.chars().count();if chars.saturating_add(length+1)>char_budget{continue;}
        let mut attached_refs=Vec::new();let mut attached_rel= BTreeSet::<String>::new();let mut attached_origins=BTreeSet::<String>::new();for id in &q.role_ids{for (text,a)in &names[id].attached_text{attached_rel.extend(a.relations.iter().cloned());attached_origins.extend(a.origins.iter().cloned());attached_refs.push(json!({"actualOriginalRoleOccurrenceId":id,"actualConditionalAttachedSourceText":text,"actualOriginalTextSourceOccurrences":a.origins,"actualSourceAttachmentRelationIds":a.relations,"actualOriginalSourceFactReferences":a.refs,"actualOriginalCompleteCompositeSourceLabel":a.composite,"actualIdenticalProjectedCoordinateAliasTargetIds":a.projection_alias_of}));}}
        if !attached_refs.is_empty(){receipt["actualSourceAttachedParticipantReferenceProofs"]=json!(attached_refs);}
        let charge=crate::cognition::engineering::resident_bytes(&receipt)?.saturating_mul(2);if bytes.saturating_add(charge)>mem{continue;}
        bytes+=charge;chars+=length+1;if receipt["actualSourceQualifiedNativeLanguageRealization"].is_object(){native_surface_count+=1;}used.insert(q.key());selected.push(q);claims.push(receipt);text.push(line);covered.extend(q.role_ids.iter().cloned());covered.extend(attached_origins);selected_rel.extend(q.relations.iter().cloned());selected_rel.extend(attached_rel);classes.insert(q.class);for id in &q.role_ids{scopes.insert(scope(&scene["occurrences"][id]));}
    }
    if selected.is_empty(){return Ok(None);}
    // Preserve all actual competing predicates/participants for the selected
    // claim groups, including the unresolved-unknown role alternatives. The
    // source graph owns full proof bodies, this receipt is the binding index.
    let groups=selected.iter().flat_map(|q|q.original.iter().filter_map(|w|w["actualConditionalSemanticAlternativeGroup"].as_str())).collect::<BTreeSet<_>>();
    let mut alternative_claims=Vec::new();let mut missing_alt=0u64;
    for q in all.values(){if used.contains(&q.key()){continue;}let same_group=q.original.iter().filter_map(|w|w["actualConditionalSemanticAlternativeGroup"].as_str()).any(|g|groups.contains(g));let same_arguments=selected.iter().any(|p|p.atom["predicate"]==q.atom["predicate"]&&p.atom["arguments"]==q.atom["arguments"]&&p.atom["negative"]!=q.atom["negative"]);
        if !same_group&&!same_arguments{continue;}let r=q.receipt();let charge=crate::cognition::engineering::resident_bytes(&r)?.saturating_mul(2);if bytes.saturating_add(charge)>mem{missing_alt+=1;continue;}bytes+=charge;alternative_claims.push(r);}
    let missing_focus=focus.difference(&covered).cloned().collect::<BTreeSet<_>>();
    let unresolved_roles=covered.iter().filter_map(|id|{let n=&names[id];let(a,complete)=names_for(n,&worlds);if n.exact_text.len()==1&&a.is_empty(){return None;}
        if complete&&a.len()==1&&!n.candidates.iter().any(|(p,r)|(r.local||r.qualified)&&p.as_str()!=a[0]){return None;}Some(json!({"actualOriginalSourceOccurrenceId":id,"actualOriginalSourceProjectedBounds":scene["occurrences"][id]["normalizedBounds"],"actualConditionalSourceRoleAlternatives":n.candidates.iter().map(|(p,r)|name_row(p,r)).collect::<Vec<_>>(),"actualExplicitUnknownSourceWorldIds":n.unknown_worlds,"actualUnknownOrCompetingSourceInterpretationRemains":true}))}).collect::<Vec<_>>();
    let unresolved_role_count=unresolved_roles.len();let more=all.len().saturating_sub(selected.len());
    if !alternative_claims.is_empty(){text.push("Other retained source predicates or participant assignments compete with that reading.".into());}
    if unresolved_role_count>0||!missing_focus.is_empty(){text.push("Some identities or requested relations are still unresolved; these source readings do not establish physical identity or cause.".into());}
    if more>0||missing_alt>0{text.push("Additional source details remain in the evidence record.".into());}
    if explain&&!selected.iter().any(|q|matches!(q.class,"acquired-native-source-inference"|"attributed-source-semantic-relation"|"joint-conditional-source-semantic-relation"|"source-event-frame")){text.push("The observed organization alone does not establish the underlying purpose or cause.".into());}
    let projection=json!({"schema":VERSION,"actualSelectedSourceSemanticClaims":claims,"actualCompetingSourceSemanticClaims":alternative_claims,"actualUnresolvedSourceParticipantReadings":unresolved_roles,"actualSourceClaimCount":all.len(),"actualPresentedSourceClaimCount":selected.len(),"actualDeferredCompetingClaimCount":missing_alt,"actualRetainedConditionalInterpretationIds":worlds,"actualSourceQualifiedNativeLanguageRealizationCount":native_surface_count,"actualOriginalRequestedSourceLanguage":s.language,"actualCompleteSourceExplanationTranslationEstablished":false,"actualOriginalSourceSemanticUnitsKeepDistinctParticipantIdentity":true,"actualSourceClaimSelectionIsNotPhysicalTruth":true});
    let cost=crate::cognition::engineering::resident_bytes(&projection)?.saturating_mul(2);if cost>mem.saturating_mul(2){return Ok(None);}
    let qualified=cl.qualified.contains_key(&Need::Overview)||cl.qualified.contains_key(&Need::Semantics)||cl.qualified.contains_key(&Need::Consequence);
    let row=json!({"schema":"asterion.control.native-whole-source-scene-explanatory-discourse/1","actualOriginalObjectiveSpan":[cl.start,cl.end],"actualOriginalObjectiveClause":cl.text,"actualOriginalObjectiveClauseSha256":asterion_store::persistence::hash(cl.text.as_bytes()),"actualOriginalNativeClauseMeaning":cl.native,"actualAcquiredObligationKind":"source-whole-scene-contextual-meaning","actualIntentAdmissionQualification":if qualified{"actual-native-source-explanation-intent"}else{"provisional-original-compound-source-operation-candidate"},"actualEvidenceQualification":"compact-original-source-semantic-claim-projection","actualSourceObligationState":if qualified{"conditional-source-contextual-explanation"}else{"provisional-intent-unresolved"},"actualSelectedSourceOccurrenceIds":covered,"actualSelectedSourceRelationIds":selected_rel,"actualOriginalSourceWitnesses":[projection],"actualUnresolvedRequestedSourceOccurrences":missing_focus,"actualUnresolvedSourceParticipantCount":unresolved_role_count,"actualUnpresentedSourceSemanticClaimCount":more,"actualIndependentOriginalSourceRepresentationPreserved":true,"physicalWorldTruthEstablished":false,"newCaptureOrExecutionAuthorized":false});
    Ok(Some((row,text.join(" "))))
}
