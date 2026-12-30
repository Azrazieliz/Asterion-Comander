//! Reuse exact original scoped multimedia role-concept acquisition in
//! ordinary conjunctive reference binding. No extra lexical model lookup.
use super::*;
fn matching_original_role(row:&Value,m:&ConstantMention,s:&Interaction)->bool{
 if !m.identity_qualified||m.source_role.is_none(){return false;}let Some(mention)=m.source_span else{return false;};let r=&row["actualOriginalNativeRole"];let original:Option<[usize;2]>=serde_json::from_value(r["originalSpan"].clone()).ok();let lexical:Option<[usize;2]>=serde_json::from_value(r["actualExactOriginalOwnerRoleLexicalSpan"].clone()).ok();let(Some(original),Some(lexical))=(original,lexical)else{return false;};
 if original[0]>lexical[0]||lexical[1]>original[1]||lexical[0]>=lexical[1]||!(mention==original||mention==lexical)||s.text.get(original[0]..original[1])!=r["originalText"].as_str()||s.text.get(lexical[0]..lexical[1])!=r["actualOriginalOwnerRoleLexicalPhrase"].as_str()||r["actualNoOriginalLexicalModifierOrConnectorDropped"]!=true{return false;}
 let role=r["actualOriginalNativeScopedRole"]["role"].as_str();if role.is_some_and(|v|Some(v)!=m.source_role.as_deref()){return false;}
 [row["actualOriginalNativeArgumentLiteral"].as_str(),r["actualOriginalOwnerRoleLexicalPhrase"].as_str(),r["originalText"].as_str()].into_iter().flatten().any(|v|norm(v)==norm(&m.literal))
}
fn original_witness(source:&Value,witness:&Value)->bool{
 if source["actualOriginalSourceOccurrenceId"]!=witness["actualOriginalSourceOccurrenceId"]{return false;}
 if let Some(q)=source.get("actualOriginalSourceCue"){return witness["actualSourceCue"]==*q;}if let Some(q)=source.get("actualConditionalSourceRoleCandidate"){return witness["actualConditionalSourceConcept"]==*q;}false
}
fn exact_role_alignment(row:&Value,m:&ConstantMention,s:&Interaction)->bool{
 if !matching_original_role(row,m,s)||row["actualOriginalRequestSource"]!=s.source||row["actualOriginalRequestSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||row["actualCompleteOriginalRoleConceptAndNominalScopeQualified"]!=true||row["actualLexicalOverlapOnlyInspectionNotSourceReferentProof"]!=false{return false;}
 let a=&row["actualOriginalScopedRoleConceptAlignment"];a["schema"]=="asterion.control.native-original-scoped-role-concept-alignment/1"&&a["actualCompleteOriginalRoleConceptAndNominalScopeQualified"]==true&&a["actualOriginalSourceRolePhrase"]==row["conditionalOriginalSourceRoleLabel"]&&a["actualOriginalOwnerRolePhrase"]==row["actualOriginalOwnerRoleLexicalPhrase"]&&a["actualRoleConceptNotObservedClassOrPhysicalIdentity"]==true&&a["actualOriginalCompleteRoleSenseAndDependencyProof"].is_object()
}
pub(super) fn acquire(s:&Interaction,scene:&Value,span:[usize;2],structure:&Value,mentions:&[MentionScope],refs:&mut BTreeMap<String,Vec<(String,Value)>>,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let mut unique=BTreeMap::<String,&ConstantMention>::new();for scope in mentions{for m in scope.values().filter(|m|m.identity_qualified&&m.source_span.is_some()){unique.entry(m.key.clone()).or_insert(m);}}
 let mut work=grant["work"].as_u64().unwrap_or(10000)/12;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;let mut resident=0u64;let mut deferred=0usize;let mut rejected=0usize;let mut additions=vec![];let mut summary=vec![];let mut unresolved=Vec::new();let mut seen=BTreeSet::<String>::new();let current_sha=asterion_store::persistence::hash(s.text.as_bytes());
 let directly_named=unique.values().filter(|m|refs.values().flatten().any(|(label,w)|w["queryPhraseNotObservedSourceLabel"]!=true&&exact_reference_match(label,&m.literal,w,Some(m),false))).map(|m|m.key.clone()).collect::<BTreeSet<_>>();
 // Index actual current label observations and their independently admitted
 // attachment witnesses; another role's text is not an alias by proximity.
 let mut by_source=BTreeMap::<String,Vec<(String,&Value)>>::new();
 for(target,entries)in refs.iter(){for(_,w)in entries{if w["queryPhraseNotObservedSourceLabel"]==true{continue;}if let Some(id)=w["actualOriginalSourceOccurrenceId"].as_str().filter(|id|*id==target.as_str()){if w["actualSourceCue"].is_object()||w["actualConditionalSourceConcept"].is_object(){by_source.entry(id.into()).or_default().push((target.clone(),w));}}
  if let(Some(source),Some(rid))=(w["actualSourceTextOccurrenceWitness"]["actualOriginalSourceOccurrenceId"].as_str(),w["actualOriginalSourceRelationId"].as_str()){let r=&scene["relations"][rid];if checked(&scene["occurrences"][source])&&r==&w["actualConditionalSourceTextAttachment"]&&r["from"]==source&&r["to"]==target.as_str()&&r["sourceFacts"].as_array().is_some_and(|v|!v.is_empty()){by_source.entry(source.into()).or_default().push((target.clone(),w));}}
 }}
 for receipt in structure.as_array().into_iter().flatten().filter(|v|v["schema"]=="asterion.control.native-original-scoped-multimedia-role-reference/2"&&v["actualOriginalObjectiveSpan"]==json!(span)&&v["actualOriginalRequestSource"]==s.source&&v["actualOriginalRequestSha256"]==current_sha){
  deferred=deferred.saturating_add(receipt["actualResourceDeferredOriginalRoleReferenceComparisons"].as_u64().unwrap_or(0)as usize);
  for(source,rows)in receipt["actualNativeOriginalMultilingualSourceRoleReferenceAlternatives"].as_object().into_iter().flatten(){let Some(targets)=by_source.get(source)else{continue;};if !checked(&scene["occurrences"][source]){continue;}
   for row in rows.as_array().into_iter().flatten(){for m in unique.values(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: current original multimedia role concept references".into());}if work==0{deferred+=1;break;}work-=1;if !exact_role_alignment(row,m,s){continue;}
    let referent=&row["actualSourceReferentWitness"];if referent["actualOriginalSourceOccurrenceId"]!=source.as_str(){rejected+=1;continue;}
    for(target,w)in targets{if work==0{deferred+=1;break;}work-=1;let direct=target==source&&original_witness(referent,w);let attached=target!=source&&original_witness(referent,&w["actualSourceTextOccurrenceWitness"]);if !(direct||attached)||!checked(&scene["occurrences"][target]){continue;}
     let key=hash(&json!([target,m.key,row["actualOriginalScopedRoleConceptAlignment"],w]));if !seen.insert(key){continue;}
     let mut witness=(**w).clone();witness["actualOriginalQualifiedRoleConceptMentionKey"]=json!(m.key);witness["actualOriginalQueryMention"]=json!(m);witness["actualOriginalQualifiedScopedRoleConceptReference"]=row.clone();witness["actualOriginalSourceOccurrenceId"]=json!(target);witness["actualRequiredOriginalSourceOccurrenceIds"]=json!([source,target]);witness["actualRoleConceptNotObservedClassOrPhysicalReferentIdentity"]=json!(true);witness["queryPhraseNotObservedSourceLabel"]=json!(true);
     if attached{witness["actualRequiredOriginalSourceRelationIds"]=json!([w["actualOriginalSourceRelationId"]]);}
     let cost=crate::cognition::engineering::resident_bytes(&witness)?.saturating_mul(2);if resident.saturating_add(cost)>memory{deferred+=1;continue;}resident+=cost;additions.push((target.clone(),m.literal.clone(),witness));summary.push(json!({"actualOriginalNativeMentionIdentity":m.key,"actualCandidateSourceOccurrenceId":target,"actualExactSourceRoleConceptOccurrenceId":source,"actualSourceRoleConceptNotPhysicalIdentity":true}));
    }
   }}
  }
  for(source,rows)in receipt["actualOriginalUnresolvedLexicalRoleInspectionAlternatives"].as_object().into_iter().flatten(){if !by_source.contains_key(source){continue;}for row in rows.as_array().into_iter().flatten(){for m in unique.values(){if work==0{deferred+=1;break;}work-=1;if directly_named.contains(&m.key)||!matching_original_role(row,m,s)||row["actualLexicalOverlapOnlyInspectionNotSourceReferentProof"]!=true{continue;}let possible=json!({"actualOriginalNativeMentionIdentity":m.key,"actualPossibleSourceRoleOccurrenceId":source,"actualOriginalUnresolvedLexicalRoleInspectionWitness":row,"actualUnresolvedSourceRoleNotAReferenceProof":true});let cost=crate::cognition::engineering::resident_bytes(&possible)?.saturating_mul(2);if resident.saturating_add(cost)>memory{deferred+=1;continue;}resident+=cost;unresolved.push(possible);}}}
 }
 drop(by_source);for(id,label,w)in additions{refs.entry(id).or_default().push((label,w));}
 Ok(json!({"schema":"asterion.control.native-current-multimedia-role-concept-query-references/1","actualOriginalQualifiedRoleConceptReferenceAlternatives":summary,"actualOriginalUnresolvedRoleConceptInspectionAlternatives":unresolved,"actualResourceDeferredOriginalRoleConceptQueryReferences":deferred,"actualIncompatibleRoleConceptQueryWitnesses":rejected,"actualNewObservedSourceLabelEstablished":false,"actualOriginalUnexaminedSourceNotRuledOut":true,"physicalWorldIdentityEstablished":false}))
}

