//! Source-clause-relative contextual reference. A named coargument from
//! another predicate is not a constraint on this pronoun. Contextual
//! continuation is established by exact original role occurrences, not
//! by searching for the answer that would make one antecedent true.
use super::*;

fn offset(s:&Interaction,text:&str)->Option<u64>{if text==s.text{Some(0)}else{let mut spans=s.text.match_indices(text);let start=spans.next()?.0;if spans.next().is_some(){None}else{Some(start as u64)}}}
fn span(v:&Value)->Option<(u64,u64)>{let(a,b)=v[0].as_u64().zip(v[1].as_u64())?;(a<b).then_some((a,b))}
fn exact_token(text:&str,n:&Value)->bool{span(&n["byteSpan"]).is_some_and(|(a,b)|text.get(a as usize..b as usize)==n["surface"].as_str())}
fn slot(n:&Value)->Option<usize>{super::super::semantic_context::native_role_slot(n["relation"].as_str()?)}
fn role_head(row:&Value)->Option<&Value>{["actualOriginalRoleHead","actualOriginalHead","actualOriginalIndependentRoleToken"].into_iter().find_map(|k|row.get(k).filter(|v|v.is_object()))}
fn role_span(row:&Value,head:&Value)->Option<(u64,u64)>{row.get("originalSourceSpan").or_else(||row.get("actualOriginalSpan")).and_then(span).or_else(||span(&head["byteSpan"]))}
fn exact_path(s:&Interaction,from:&Atom,to:&Atom,path:&Value)->bool{
 if path.is_null(){return from==to;}
 let Some(edges)=path.as_array().filter(|v|!v.is_empty())else{return false;};
 if edges.iter().any(|e|{let map=&e["mapping"];let a=map["sourcePredicate"].as_str().is_some_and(|v|v.starts_with("ja:unmarked:"));let b=map["targetPredicate"].as_str().is_some_and(|v|v.starts_with("ja:unmarked:"));a!=b||(a||b)&&map["polarityFlip"]==true||e["actualOwnerConfirmedCorrectionTransferEvidence"].is_object()})||!super::super::role_equivalence_learning::qualified_mapping_path_live(s,from,to,path){return false;}
 if edges.iter().any(|e|e["actualRequiredSourceConcept"].is_string()||e["actualRequiredTargetConcept"].is_string()){
  let Some(sense)=edges[0]["actualSourceSenseConstraint"].as_str()else{return false;};return super::super::role_equivalence_learning::frontier_mapping_live(s,from,to,sense,path).unwrap_or(false);
 }
 true
}
/// Reopen candidate anchors against the exact currently parsed clause.
/// Dependent roles from other clauses are intentionally not current
/// coarguments. Only independently localized literal semantic slots can
/// contribute to automatic contextual continuation.
pub(in crate::cognition::workspace) fn qualify(s:&Interaction,model:&control_language_structure::StructureModel,nodes:&[Value],target:u64,text:&str,anchors:&Value,memory:u64,c:Option<&AtomicBool>)->Value{
 if c.is_some_and(|v|v.load(Ordering::Acquire)){return Value::Null;}
 let retained_languages=s.discourse["sourceRoleDiscourse"].as_array().into_iter().flatten().filter_map(|row|row["originalSourceLanguage"].as_str()).collect::<BTreeSet<_>>();
 let key=digest("control.exact-request-local-original-reference-role-context",&json!([s.source,s.source_text_origin_offset,asterion_store::persistence::hash(s.text.as_bytes()),asterion_store::persistence::hash(text.as_bytes()),model.revision,nodes,target,anchors,memory,c.is_some(),s.time,s.knowledge.revision,super::super::super::meaning_context::project_identity(s),s.evidence.source_packet_lease(),s.discourse["sourceNativeSemanticMeaningContext"]["digest"],retained_languages,s.discourse["roleEquivalenceLearning"]])).ok();
 if let Some(value)=key.as_ref().and_then(|k|super::super::semantic_context::cached_reference_role_context(k)){return value;}
 let value=qualify_uncached(s,model,nodes,target,text,anchors,memory,c);
 if !c.is_some_and(|v|v.load(Ordering::Acquire)){if let Some(key)=key{super::super::semantic_context::cache_reference_role_context(key,&value,memory);}}
 value
}
fn qualify_uncached(s:&Interaction,model:&control_language_structure::StructureModel,nodes:&[Value],target:u64,text:&str,anchors:&Value,memory:u64,c:Option<&AtomicBool>)->Value{
 let Some(shift)=offset(s,text)else{return Value::Null;};
 let Some(mention)=nodes.iter().find(|n|n["id"].as_u64()==Some(target)&&n["partOfSpeech"]=="PRON"&&exact_token(text,n))else{return Value::Null;};
 let Some(parent)=mention["head"].as_u64()else{return Value::Null;};let Some(governor)=nodes.iter().find(|n|n["id"].as_u64()==Some(parent)&&exact_token(text,n))else{return Value::Null;};
 let Some(mention_slot)=slot(mention)else{return Value::Null;};
 let absolute=|a:u64,b:u64|Some([s.source_text_origin_offset.checked_add(shift)?.checked_add(a)?,s.source_text_origin_offset.checked_add(shift)?.checked_add(b)?]);
 let mut filtered=vec![];let mut literal_roles=BTreeMap::<usize,Value>::new();let mut competing=false;
 for row in anchors.as_array().into_iter().flatten(){
  let Some(candidate)=role_head(row)else{continue;};let Some(id)=candidate["id"].as_u64().filter(|n|*n!=target)else{continue;};
  let Some(head)=nodes.iter().find(|n|n["id"].as_u64()==Some(id)&&*n==candidate&&n["head"].as_u64()==Some(parent)&&exact_token(text,n))else{continue;};
  let Some(role)=slot(head).filter(|n|*n!=mention_slot)else{continue;};let Some((a,b))=role_span(row,head)else{continue;};let Some((ha,hb))=span(&head["byteSpan"])else{continue;};
  if a>ha||hb>b{return Value::Null;}let Some(raw)=text.get(a as usize..b as usize)else{continue;};let Some(entity)=row["entity"].as_str()else{continue;};
  let Some(range)=absolute(a,b)else{continue;};let literal=super::super::semantic_context::normalized(raw)==super::super::semantic_context::normalized(entity);
  let mut receipt=row.clone();receipt["actualCurrentExactClauseRoleAnchor"]=json!(true);receipt["actualCurrentCanonicalRoleSlot"]=json!(role);receipt["actualCurrentOriginalSource"]=json!(s.source);receipt["actualCurrentOriginalAbsoluteRoleSpan"]=json!(range);receipt["actualExactCurrentOriginalRoleText"]=json!(raw);receipt["actualCurrentGoverningPredicateTokenId"]=json!(parent);receipt["actualDirectSourceLiteralRoleAnchor"]=json!(literal);
  if literal{
   if literal_roles.get(&role).is_some_and(|v|v!=&json!(entity)){competing=true;}
   literal_roles.insert(role,json!(entity));
  }
  filtered.push(receipt);
 }
 if let Some(mut relation)=super::predicate_anchor(s,model,nodes,target,text,memory,c){
  // The actual current role pattern must include every immediate
  // semantic coargument, with no hidden role, unknown interrogative,
  // nominal coordination, or cross-clause attachment.
  let roles=nodes.iter().filter(|n|n["head"].as_u64()==Some(parent)).filter_map(|n|slot(n).map(|p|(p,n))).collect::<Vec<_>>();
  let unique=roles.iter().map(|(p,_)|*p).collect::<BTreeSet<_>>();
  let complete=roles.len()==unique.len()&&unique.len()>=2&&unique.iter().copied().eq(0..unique.len())&&unique.contains(&mention_slot)&&literal_roles.len()+1==unique.len()&&literal_roles.keys().all(|i|unique.contains(i))&&!competing&&
      roles.iter().all(|(_,n)|n["id"].as_u64()==Some(target)||matches!(n["partOfSpeech"].as_str(),Some("NOUN"|"PROPN")))&&governor["head"]==0&&
      !nodes.iter().any(|n|n["head"].as_u64()==Some(parent)&&n["relation"].as_str().is_some_and(|r|matches!(r.split(':').next(),Some("advcl"|"ccomp"|"xcomp"|"conj"))));
  if complete&&model.language!="ja"{
   let predicates=relation["actualExactNativePredicateCandidates"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
   if predicates.len()==1{
    let predicate=predicates.first().unwrap().to_string();let terms=(0..unique.len()).map(|i|if i==mention_slot{json!({"var":"__original_reference_occurrence"})}else{literal_roles[&i].clone()}).collect::<Vec<_>>();
    let original=Atom{predicate,arguments:terms,negative:nodes.iter().any(|n|n["head"].as_u64()==Some(parent)&&n["tag"].as_str().is_some_and(|t|t.contains("Polarity=Neg")))};
    if original.validate(false).is_ok(){
     let mut patterns=vec![json!({"actualOriginalSourceRolePattern":original,"actualProjectedRolePattern":original,"actualOriginalSourceRoleMappingPath":Value::Null})];let mut exhaustive=true;
     if super::super::role_equivalence_learning::has_original_role_mapping(s,&original.predicate,original.arguments.len()){
      // Reuse the same source-qualified role closure as ordinary
      // reasoning. Physical admission is not an intelligence ceiling;
      // unfinished projection cannot resolve an ambiguous reference.
      if let Some(cancel)=c{
       let mut cursor=Value::Null;let grant=json!({"work":memory/64,"memoryBytes":memory/4});
       match super::super::role_equivalence_learning::contextual_projection(s,&original,&model.language,&mut cursor,&grant,cancel){
        Ok(result)if result["state"]=="complete"&&result["actualCompleteSourceRoleStates"]==true=>{
         for row in result["candidates"].as_array().into_iter().flatten(){let Ok(target)=decode::<Atom>(&row["atom"],"source-contextual reference role projection")else{exhaustive=false;continue;};if row["sourceDisjointValidated"]!=true||!exact_path(s,&original,&target,&row["mappingPath"]){exhaustive=false;continue;}
          patterns.push(json!({"actualOriginalSourceRolePattern":original,"actualProjectedRolePattern":target,"actualOriginalSourceRoleMappingPath":row["mappingPath"]}));
         }
        },_=>exhaustive=false
       }
      }else{exhaustive=false;}
     }
     let mut by_predicate=BTreeMap::<String,BTreeSet<String>>::new();for row in &patterns{if let Ok(atom)=decode::<Atom>(&row["actualProjectedRolePattern"],"actual contextual reference projected form"){by_predicate.entry(atom.predicate.clone()).or_default().insert(json!(atom.arguments).to_string());}}
     if by_predicate.values().any(|forms|forms.len()>1){exhaustive=false;}
     let catalog=super::super::cross_context_correction::reachable_owner_role_catalog_pin(s,&original).ok();exhaustive&=catalog.is_some();
     relation["actualCompleteCurrentClauseRolePattern"]=json!({"actualReachableOriginalOwnerRoleCatalogPin":catalog,"actualSourceRoleCatalogOriginalPattern":original,"actualOriginalOwnerSource":s.source,"actualOriginalWholeSourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalOwnerTextSpan":[s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)],"actualOriginalClauseSha256":asterion_store::persistence::hash(text.as_bytes()),"actualOriginalMentionSpan":span(&mention["byteSpan"]).and_then(|(a,b)|absolute(a,b)),"actualCurrentCanonicalReferenceSlot":mention_slot,"actualCurrentGoverningPredicate":governor, "actualOriginalStructureRevision":model.revision,"actualCurrentSourceLanguage":model.language,"actualOriginalExactOtherRoleAnchors":filtered,"actualOriginalRolePatternProjections":patterns,"actualAllQualifiedOriginalRolePatternsRetained":exhaustive,"actualCompleteCurrentCoargumentRoleCoverage":true,"actualOriginalRelationContextNotAnswerProof":true});
    }
   }
  }
  filtered.push(relation);
 }
 json!(filtered)
}
fn catalog_live(s:&Interaction,context:&Value)->bool{
 let Some(language)=context["actualCurrentSourceLanguage"].as_str()else{return false;};
 if language=="en"{if context["actualOriginalStructureRevision"]!=control_language_structure::embedded::MODEL_REVISION{return false;}}
 else{let memory=s.meaning_memory_grant;if memory==0||control_language_structure::multilingual_pack::get(language,memory).ok().flatten().is_none_or(|pack|context["actualOriginalStructureRevision"]!=pack.model.revision){return false;}}
 let Ok(original)=decode::<Atom>(&context["actualSourceRoleCatalogOriginalPattern"],"actual original reference role catalog scope")else{return false;};
 context["actualReachableOriginalOwnerRoleCatalogPin"].as_str().is_some_and(|pin|super::super::cross_context_correction::reachable_owner_role_catalog_pin(s,&original).ok().as_deref()==Some(pin))
}
fn context(p:&Profile)->Option<&Value>{p.source_morphology["actualCurrentExplicitRoleOccurrences"].as_array()?.iter().find_map(|row|row.get("actualCompleteCurrentClauseRolePattern").filter(|v|v["actualAllQualifiedOriginalRolePatternsRetained"]==true&&v["actualCompleteCurrentCoargumentRoleCoverage"]==true))}
pub(super) fn available(p:&Profile)->bool{context(p).is_some()}
fn projected_patterns(context:&Value)->Option<Vec<Atom>>{
 let rows=context["actualOriginalRolePatternProjections"].as_array()?;let mut unique=BTreeMap::<String,Atom>::new();
 for row in rows{let atom=decode::<Atom>(&row["actualProjectedRolePattern"],"exact source role pattern replay").ok()?;unique.insert(atom.key(),atom);}
 (!unique.is_empty()).then(||unique.into_values().collect())
}
pub(super) fn targeted_occurrences(s:&Interaction,p:&Profile,cancel:Option<&AtomicBool>)->Option<std::sync::Arc<super::source_occurrences::Occurrences>>{
 let context=context(p)?;if !catalog_live(s,context){return None;}let patterns=projected_patterns(context)?;
 let a=&s.discourse["actualCompoundAdjacentContext"];let adjacent=a["actualNoInterveningOriginalScope"]==true&&a["actualOriginalSource"]==s.source&&a["actualCurrentClauseOffset"].as_u64()==Some(s.source_text_origin_offset)&&a["actualPriorClauseOrdinal"].as_u64().and_then(|v|v.checked_add(1))==a["actualCurrentClauseOrdinal"].as_u64()&&a["actualAdjacentOriginalSourceProofDigest"].as_str().is_some_and(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()))&&span(&a["actualPriorClauseSpan"]).is_some_and(|(_,b)|b<=s.source_text_origin_offset);
 let only=adjacent.then(||BTreeSet::from([s.source.clone()]));
 super::super::semantic_context::reference_pattern_occurrences(s,&patterns,only.as_ref(),cancel)
}

fn pattern_match(pattern:&Atom,prior:&Atom,entity:&str,slot:usize)->bool{
 if pattern.predicate!=prior.predicate||pattern.arguments.len()!=prior.arguments.len(){return false;}
 let mut reference=0;for(index,(expected,actual))in pattern.arguments.iter().zip(&prior.arguments).enumerate(){
  if expected["var"]=="__original_reference_occurrence"{if index!=slot||actual.as_str()!=Some(entity){return false;}reference+=1;}else if expected!=actual{return false;}
 }reference==1
}
/// Match only the actual independent owner source's named role
/// occurrence, never an inferred answer node or the truth of the query.
pub(super) fn original_match(s:&Interaction,p:&Profile,occurrence:&Value)->Option<Value>{
 let context=context(p)?;if occurrence["actualOriginalIndependentAdmittedMeaningOccurrence"]!=true&&occurrence["actualReferenceRoleOccurrenceInvariantAcrossCompleteReadings"]!=true||occurrence["actualSourceMentionNotAPropositionProof"]!=true||
    occurrence["actualOriginalRoleOccurrence"]["actualSourceLiteralOccurrenceRoleNotIndependentlyLocalized"]==true||
    !matches!(occurrence["actualOriginalMentionScopeMode"].as_str(),Some("native-context"|"source-attributed"|"reported")){return None;}
 let source=occurrence["actualOriginalSource"].as_str()?;if source==s.source&&occurrence["actualOriginalRoleSpan"][1].as_u64().is_none_or(|end|end>s.source_text_origin_offset)||!super::super::semantic_context::contextual_root_available(s,source){return None;}
 let entity=occurrence["entity"].as_str()?;let slot=usize::try_from(occurrence["slot"].as_u64()?).ok()?;
 let prior=decode::<Atom>(&occurrence["actualSourceMentionAtom"],"actual prior original antecedent source relation").ok()?;
 let mut proofs=vec![];
 for row in context["actualOriginalRolePatternProjections"].as_array().into_iter().flatten(){
  let original=decode::<Atom>(&row["actualOriginalSourceRolePattern"],"original reference role pattern").ok()?;
  let projected=decode::<Atom>(&row["actualProjectedRolePattern"],"projected reference role pattern").ok()?;
  if pattern_match(&projected,&prior,entity,slot)&&exact_path(s,&original,&projected,&row["actualOriginalSourceRoleMappingPath"]){proofs.push(row.clone());}
 }
 if proofs.is_empty(){return None;}
 Some(json!({"actualOriginalAntecedentOccurrence":occurrence,"actualCurrentClauseRoleContext":context,"actualMatchedSourceRolePatterns":proofs,"actualExactSameOtherSourceRoles":true,"actualReferencePragmaticContinuationNotWorldTruth":true,"actualNoQueryOutcomeUsedForReference":true}))
}
fn scope_key(row:&Value)->String{json!([row["actualOriginalSource"],row["actualOriginalSourceSpan"]]).to_string()}
fn occurrence_inventory(scope:&super::source_occurrences::Occurrences,only:Option<&BTreeSet<String>>)->Option<String>{
 let mut rows=BTreeSet::<String>::new();for row in scope.by_source.values().flatten(){
  if only.is_some_and(|keys|!keys.contains(&scope_key(row))){continue;}
  rows.insert(digest("control.exact-contextual-reference-original-role-occurrence",&json!([row["actualSourceRoleOccurrenceIdentity"],row["actualOriginalSourceSpan"],row["actualOriginalRoleSpan"],row["actualSourceMentionAtom"],row["actualOriginalMeaningDigest"],row["actualSourceMeaningAdmission"],row["actualOriginalIndependentAdmittedMeaningOccurrence"],row["actualReferenceRoleOccurrenceInvariantAcrossCompleteReadings"]])).ok()?);
 }digest("control.exact-reference-role-source-occurrence-inventory",&json!(rows)).ok()
}
pub(super) fn attach_unique(s:&Interaction,p:&Profile,rows:&mut BTreeMap<String,Value>,matches:&BTreeMap<String,Vec<Value>>,targeted:&super::source_occurrences::Occurrences){
 if !available(p)||matches.len()!=1||!targeted.actual_resource_deferred_sources.is_empty()||!targeted.unresolved.is_empty(){return;}
 let (entity,proofs)=matches.first_key_value().unwrap();
 // A genuinely competing conditional/desire source role is not a
 // current-world premise, but it can still be the intended referent.
 // Keep it unresolved rather than automatically choose an actual-world
 // source simply because it has more available factual evidence.
 if targeted.by_source.values().flatten().any(|r|r["entity"].as_str().is_some_and(|name|name!=entity.as_str()&&rows.contains_key(name))&& !matches!(r["actualOriginalMentionScopeMode"].as_str(),Some("native-context"|"source-attributed"|"reported"))){return;}
 let competing=rows.keys().cloned().collect::<Vec<_>>();let Some(row)=rows.get_mut(entity)else{return;};
 let scope_ids=targeted.by_source.values().flatten().map(scope_key).collect::<BTreeSet<_>>();let Some(inventory)=occurrence_inventory(targeted,None)else{return;};
 if proofs.is_empty(){return;}
 // Targeted replay considered all original competing readings
 // satisfying the complete current source-role pattern. Broad unresolved
 // unrelated scopes remain retained but do not masquerade as specific
 // competing antecedents for this original contextual role.
 row["actualReferenceRequiresExplicitChoice"]=json!(false);
 let roots=row["sourceRoots"].as_array_mut();if let Some(roots)=roots{
  for source in targeted.by_source.keys(){let value=json!(source);if !roots.contains(&value){roots.push(value);}}
  for proof in proofs{
   for source in proof["actualOriginalAntecedentOccurrence"]["sourceRoots"].as_array().into_iter().flatten(){if !roots.contains(source){roots.push(source.clone());}}
   for path in proof["actualMatchedSourceRolePatterns"].as_array().into_iter().flatten().flat_map(|r|r["actualOriginalSourceRoleMappingPath"].as_array().into_iter().flatten()){
    for key in ["fitSources","heldoutSources","actualOriginalLexicalOriginSources"]{for source in path[key].as_array().into_iter().flatten(){if !roots.contains(source){roots.push(source.clone());}}}
   }
 }}
 row["actualSourceRoleContextSelection"]=json!({"actualSelectedReferenceEntity":entity,"actualIndependentOriginalSourceRoleContinuationProofs":proofs, "actualRetainedOtherPragmaticAlternatives":competing, "actualRelevantOriginalRoleSearchSourceRoots":targeted.by_source.keys().collect::<Vec<_>>(),"actualRelevantOriginalRoleSearchSourceScopes":scope_ids,"actualExactOriginalRelevantRoleOccurrenceInventory":inventory,"actualOtherOriginalScopeUncertaintyRetainedCount":row["actualInterveningOriginalUnresolvedReferenceScopes"].as_array().map_or(0,Vec::len),"actualCompleteRetainedSourceRoleSearch":true,"actualOriginalReferenceSource":s.source,"actualSourceRoleContextNotFactualIdentity":true});
}
pub(super) fn context_choice(rows:&BTreeMap<String,Value>)->Option<String>{
 let mut selected=rows.iter().filter(|(_,r)|r["actualSourceRoleContextSelection"]["actualCompleteRetainedSourceRoleSearch"]==true&&r["actualReferenceRequiresExplicitChoice"]!=true);
 let(name,_)=selected.next()?;selected.next().is_none().then(||name.clone())
}
fn same_original_occurrence(current:&Value,prior:&Value)->bool{
 ["actualSourceRoleOccurrenceIdentity","entity","slot","actualOriginalRoleSpan","actualOriginalRoleOccurrence","actualOriginalOwnerSemanticSourcePin","actualOriginalMeaningDigest","actualOriginalMeaningExpression","actualSourceMentionAtom","actualOriginalMentionScopeMode"].iter().all(|field|current[*field]==prior[*field])&&
 prior["sourceRoots"].as_array().is_some_and(|roots|roots.iter().all(|root|current["sourceRoots"].as_array().is_some_and(|v|v.contains(root))))&&
 (current["actualOriginalIndependentAdmittedMeaningOccurrence"]==true||current["actualReferenceRoleOccurrenceInvariantAcrossCompleteReadings"]==true)
}
pub(super) fn receipt_live(s:&Interaction,row:&Value)->bool{
 let selection=&row["actualSourceRoleContextSelection"];if selection.is_null(){return true;}
 if selection["actualSelectedReferenceEntity"]!=row["entity"]||selection["actualCompleteRetainedSourceRoleSearch"]!=true{return false;}
 let Some(proofs)=selection["actualIndependentOriginalSourceRoleContinuationProofs"].as_array().filter(|v|!v.is_empty())else{return false;};
 let context=&proofs[0]["actualCurrentClauseRoleContext"];
 let Some(source_roots)=selection["actualRelevantOriginalRoleSearchSourceRoots"].as_array().map(|rows|rows.iter().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>())else{return false;};
 if source_roots.is_empty()||source_roots.iter().any(|source|!super::super::semantic_context::contextual_root_available(s,source))||!catalog_live(s,context){return false;}
 let Some(patterns)=projected_patterns(context)else{return false;};
 let Some(current)=super::super::semantic_context::reference_pattern_occurrences(s,&patterns,Some(&source_roots),None)else{return false;};
 let Some(scopes)=selection["actualRelevantOriginalRoleSearchSourceScopes"].as_array().map(|rows|rows.iter().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>())else{return false;};
 if scopes.is_empty()||!current.actual_resource_deferred_sources.is_empty()||current.unresolved.values().flatten().any(|row|scopes.contains(&scope_key(row)))||
    occurrence_inventory(&current,Some(&scopes)).as_deref()!=selection["actualExactOriginalRelevantRoleOccurrenceInventory"].as_str(){return false;}
 proofs.iter().all(|proof|{
  let occurrence=&proof["actualOriginalAntecedentOccurrence"];let candidate_context=&proof["actualCurrentClauseRoleContext"];
  if candidate_context!=context||occurrence["entity"]!=row["entity"]||context["actualAllQualifiedOriginalRolePatternsRetained"]!=true{return false;}
  let Some(antecedent_source)=occurrence["actualOriginalSource"].as_str()else{return false;};
  if !source_roots.contains(antecedent_source)||!current.by_source.get(antecedent_source).is_some_and(|rows|rows.iter().any(|r|same_original_occurrence(r,occurrence))){return false;}
  let Some(source)=context["actualOriginalOwnerSource"].as_str()else{return false;};if source==s.source{
   let Some((a,b))=span(&context["actualOriginalOwnerTextSpan"])else{return false;};let Some(a)=a.checked_sub(s.source_text_origin_offset)else{return false;};let Some(b)=b.checked_sub(s.source_text_origin_offset)else{return false;};let Some(text)=s.text.get(a as usize..b as usize)else{return false;};
   if context["actualOriginalWholeSourceSha256"]!=asterion_store::persistence::hash(text.as_bytes()){return false;}
  }else if !super::super::semantic_context::contextual_root_available(s,source){return false;}
  let(Ok(prior),Some(entity),Some(slot))=(decode::<Atom>(&occurrence["actualSourceMentionAtom"],"retained original reference relation"),occurrence["entity"].as_str(),occurrence["slot"].as_u64().and_then(|v|usize::try_from(v).ok()))else{return false;};
  proof["actualMatchedSourceRolePatterns"].as_array().is_some_and(|patterns|!patterns.is_empty()&&patterns.iter().all(|r|{
   let(Ok(original),Ok(projected))=(decode::<Atom>(&r["actualOriginalSourceRolePattern"],"retained reference source form"),decode::<Atom>(&r["actualProjectedRolePattern"],"retained reference projected form"))else{return false;};
   context["actualOriginalRolePatternProjections"].as_array().is_some_and(|v|v.contains(r))&&pattern_match(&projected,&prior,entity,slot)&&exact_path(s,&original,&projected,&r["actualOriginalSourceRoleMappingPath"])
  }))
 })
}
