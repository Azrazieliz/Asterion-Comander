//! Shared native expressive continuity. Character source identity conditions
//! only presentation and attention; no separate worldview, truth, or authority.
//! Exact displayed initiative is different from a merely generated proposal.
use super::*;

fn pin(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
fn current_receipt(root:&str,sha:&str,kind:&str,text:&str,facts:&[Fact],predicate:&str)->Option<Value>{
 if kind!="typed-observation"||exact_hash(text)!=sha||root.rsplit_once(':').is_none_or(|(_,p)|p!=sha)||facts.len()!=1{return None;}
 let body:Value=serde_json::from_str(text).ok()?;let f=&facts[0];
 if f.id!=format!("{root}:source:fact")||f.epistemic!=Epistemic::Observed||f.atom.negative||f.atom.predicate!=predicate||f.sources.as_slice()!=[root]||f.atom.arguments.as_slice()!=[json!(root),body.clone()]||body["externalEffectsAuthorized"]!=false{return None;}Some(body)
}
/// The explicit foreground owner choice is the only permission to speak a
/// distinct native initiative as part of this answer. Visual context, affect,
/// task success or source familiarity cannot establish that preference.
pub(super) fn spoken_initiative_preference(s:&Interaction)->Option<String>{
 if !s.source.starts_with("transient:")||s.evidence.source_packet_lease().is_none(){return None;}
 let mut candidates=Vec::new();for(root,sha,kind,text,facts)in s.evidence.original_elysium_presence_sources(){if !root.starts_with("reviewed-elysium-initiative-preference:"){continue;}
  let Some(b)=current_receipt(root,sha,kind,text,facts,"elysium_owner_explicit_foreground_initiative_preference")else{continue;};if b["schema"]=="asterion.control.elysium-foreground-initiative-preference/1"&&b["actualForegroundConversation"].as_str().is_some_and(|v|v.starts_with("elysium-screen:"))&&b["actualOwnerSelectedContextualInitiativeSpeech"]==true&&b["foregroundOnly"]==true&&b["actualOwnerSelectionElapsedMs"].as_u64().is_some()&&b["newCaptureOrExternalExecutionAuthorized"]==false{candidates.push(root.to_owned());}
 }if candidates.len()==1{candidates.pop()}else{None}
}
/// Exact source-separated character profile; no trait is invented from the
/// displayed name. Native document clauses that actually acquired typed
/// meanings remain linked by their original fact identity and source span.
pub(super) fn profile(s:&Interaction,live:&Live,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let mut documents=BTreeMap::new();let mut representations=Vec::new();
 for (root,sha,kind,text,facts) in s.evidence.original_elysium_presence_sources(){
  if root.starts_with("reviewed-elysium-character:")&&kind=="document"&&exact_hash(text)==sha&&root==format!("reviewed-elysium-character:{sha}"){documents.insert(root.to_owned(),sha.to_owned());}
  if root.starts_with("reviewed-elysium-character-representation:"){if let Some(b)=current_receipt(root,sha,kind,text,facts,"elysium_current_reviewed_character_representation"){if b["schema"]=="asterion.control.reviewed-elysium-character-representation/1"&&b["actualDisplayedSourceAuthorityReviewed"]==true&&b["speakerIdentityEstablished"]==false{representations.push((root.to_owned(),b));}}}
 }
 if documents.len()!=1{return Ok(Value::Null);}let(root,sha)=documents.into_iter().next().unwrap();let display=representations.into_iter().filter(|(_,r)|r["exactOwnerReviewedCharacterDocumentSource"]==root).collect::<Vec<_>>();if display.len()>1{return Ok(Value::Null);}
 let mut roots=BTreeSet::from([root.clone()]);if let Some((r,_))=display.first(){roots.insert(r.clone());}if !roots.is_subset(&live.reviewed_roots){return Ok(Value::Null);}
 let profile=hash(&json!([root,sha,display.first().map(|(r,_)|r)]));let mut work=grant["work"].as_u64().unwrap_or(0)/32;let mut evidence=Vec::new();let mut seen=BTreeSet::new();let mut character_roles=BTreeSet::new();let mut evidence_bytes=0u64;let memory=grant["memoryBytes"].as_u64().unwrap_or(0)/64;
 for f in s.knowledge.bases.iter().rev(){if work==0{break;}work-=1;stop(c)?;if f.sources.as_slice()!=[root.as_str()]||!f.valid.contains(s.time){continue;}
  if let Some(span)=s.evidence.exact_attributed_document_clause(f)?{if seen.insert(f.id.clone()){
    let body=&f.atom.arguments[1];let native_atom=body.get("actualOriginalCompleteNativeSourceAtom").filter(|_|body["actualNoCompetingAdmittedSourceRoleAlternative"]==true).and_then(|v|decode::<Atom>(v,"character original role atom").ok());
    let terms=native_atom.as_ref().map(atom_pattern).unwrap_or_default();let row=json!({"actualOriginalFactId":f.id,"actualSourceClauseIdentity":hash(&span),"actualNativeRoleMeaningDigest":hash(&json!(f.atom)),"actualExactCharacterRoleTermDigests":terms,"characterDescriptionNotCurrentWorldFact":true});let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if evidence_bytes.saturating_add(cost)>memory{break;}evidence_bytes+=cost;character_roles.extend(terms);evidence.push(row);
  }}
 }
 Ok(json!({"actualEmbodiedProfileIdentity":profile,"actualReviewedCharacterSourceRoots":roots,"actualCharacterDocumentSha256":sha,"actualSourceDerivedCharacterRoleEvidence":evidence,"actualCharacterSemanticRoleTerms":character_roles,"actualNativeCharacterSourceSemanticsComplete":false,"characterAnchorNotAnOwnerIdentity":true,"externalEffectsAuthorized":false}))
}
/// Semantic-role context, not a bag of task keywords. Different senders or
/// reference values can share a role pattern without sharing factual claims.
fn atom_pattern(a:&Atom)->BTreeSet<String>{
 let mut result=BTreeSet::new();result.insert(hash(&json!(["native-role",a.predicate,a.arguments.iter().map(|v|if v.is_string(){"entity"}else if v.is_number(){"number"}else if v.get("var").is_some(){"variable"}else{"structured"}).collect::<Vec<_>>(),a.negative])));
 // The native canonical entity identity, not its surface spelling, is a
 // contextual anchor. Never generalise a literal into a character trait.
 for v in &a.arguments{if v.is_string(){result.insert(hash(&json!(["native-entity",v])));}}result
}
pub(super) fn role_pattern(s:&Interaction)->BTreeSet<String>{
 let mut result=BTreeSet::new();if let Some(act)=s.meaning["act"].as_str(){result.insert(hash(&json!(["act",act])));}
 for atom in s.meaning["atoms"].as_array().into_iter().flatten(){let Ok(a)=decode::<Atom>(atom,"native presence original role")else{continue;};result.extend(atom_pattern(&a));}
 result
}
fn role_similarity(a:&BTreeSet<String>,b:&BTreeSet<String>)->f64{let n=a.union(b).count();if n==0{0.}else{a.intersection(b).count()as f64/n as f64}}
/// Adaptive expressive estimate uses source-disjoint earlier cognitive
/// experiences only. Uncertainty, interruption and context changes affect
/// manner; no personality labels force a factual or action result.
pub(super) fn continuity(s:&Interaction,prior:&[Value],profile:&Value,metrics:&Value)->Value{
 let roles=role_pattern(s);let identity=&profile["actualEmbodiedProfileIdentity"];let mut total=0.;let mut engage=0.;let mut reserve=0.;let mut seen=BTreeSet::new();let mut supports=Vec::new();
 for (age,row) in prior.iter().rev().enumerate(){if row["actualEmbodiedProfileIdentity"]!=*identity||row["originalUtteranceSource"]==s.source||!row["originalUtteranceSource"].as_str().is_some_and(|r|seen.insert(r.to_owned())){continue;}
  let overlap=role_similarity(&roles,&strings(&row["actualOriginalRolePattern"]));let previous=&row["actualCognitiveAppraisal"];
  let Some((e,u))=previous["evidenceSeekingEngagement"].as_f64().zip(previous["sourceUncertainty"].as_f64()).filter(|(e,u)|(0.0..=1.0).contains(e)&&(0.0..=1.0).contains(u))else{continue;};
  // Old, relevant original experiences can still influence a new role.
  let weight=(0.12+0.88*overlap)/(1.+age as f64*0.08);total+=weight;engage+=weight*e;reserve+=weight*u;
  supports.push(json!({"actualPriorPresenceObservationIdentity":row["actualPresenceObservationIdentity"],"actualSemanticRoleOverlap":overlap,"actualCurrentInfluenceWeight":weight}));
 }
 let character_overlap=role_similarity(&roles,&strings(&profile["actualCharacterSemanticRoleTerms"]));
 let current=|key:&str|metrics[key].as_f64().unwrap_or(0.5).clamp(0.,1.);let engagement=(engage+current("evidenceSeekingEngagement"))/(1.+total);let precision=(reserve+current("sourceUncertainty"))/(1.+total);
 // Source-backed character relevance is attention, never agreement with an
 // attributed proposition or an inferred personality trait. It increases
 // engagement only when the actual native semantic concepts overlap.
 let engagement=(engagement+(1.-engagement)*character_overlap*0.2).clamp(0.,1.);
 json!({"actualEmbodiedProfileIdentity":identity,"actualOriginalRolePattern":roles,"actualIndependentPriorExperienceInfluences":supports,"actualExpressiveContinuityEngagement":engagement,"actualExpressiveContinuityReserve":precision,"actualEffectiveExperienceMass":total,"actualCurrentCharacterSemanticRelevance":character_overlap,"historicalStyleNotCurrentTruthOrOwnerIntent":true,"externalEffectsAuthorized":false})
}
/// Reopen only actual display receipts that exactly match a committed native
/// proposal. A generated suggestion is not assumed to be displayed or heard.
pub(super) fn displayed(s:&Interaction,live:&Live,prior:&[Value])->Vec<Value>{
 let mut seen=BTreeSet::new();let mut rows=Vec::new();for(root,sha,kind,text,facts)in s.evidence.original_elysium_presence_sources(){
  if !root.starts_with("reviewed-elysium-presence:"){continue;}let Some(b)=current_receipt(root,sha,kind,text,facts,"elysium_actual_native_initiative_displayed")else{continue;};
  if b["schema"]!="asterion.control.elysium-native-initiative-display/1"||b["actualDisplayedInForeground"]!=true||b["ownerReadOrUnderstoodEstablished"]!=false||b["ownerApprovalOrNewExecutionEstablished"]!=false||!pin(&b["actualPresenceObservationIdentity"])||!pin(&b["actualPresenceInitiativeIdentity"])||!pin(&b["actualGroundedPresentationTextSha256"]){continue;}
  let dependencies=strings(&b["actualSourceRoots"]);if dependencies.is_empty()||!dependencies.is_subset(&live.roots)||!live.reviewed_roots.contains(root){continue;}
  let Some(old)=prior.iter().find(|r|r["actualPresenceObservationIdentity"]==b["actualPresenceObservationIdentity"]&&r["originalUtteranceSource"]==b["actualOriginalUtteranceSource"]&&r["actualProposedInitiativeIdentity"]==b["actualPresenceInitiativeIdentity"]&&r["actualProposedInitiativeTextSha256"]==b["actualGroundedPresentationTextSha256"]&&r["actualOriginalAnswerSha256"]==b["actualOriginalAnswerSha256"]&&r["actualProposedInitiativeSourceRoots"]==b["actualSourceRoots"])else{continue;};
  if !seen.insert(b["actualPresenceInitiativeIdentity"].to_string()){continue;}
  rows.push(json!({"actualDisplaySourceRoot":root,"actualPresenceObservationIdentity":old["actualPresenceObservationIdentity"],"actualPresenceInitiativeIdentity":b["actualPresenceInitiativeIdentity"],"ownerReplyOrAgreementNotEstablished":true,"sourceDisplayObservedOnly":true}));
 }rows
}
