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
/// Project canonical semantics into separable expressive context features.
/// Relations/concepts provide actual semantic overlap; operator topology
/// supplies contextual manner only after substantive meaning is shared.
/// Variables, source-specific term IDs and unselected senses may not make
/// unrelated objectives appear semantically identical.
fn graph_role_context(s:&Interaction,live:&Live,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 use semantic::meaning_graph::{Expression,TermKind,Qualification,ContextLinkKind,Modality,SpeechForce};
 let Some((g,roots))=meaning_context::accepted_query_projection(s)?else{return Ok(Value::Null);};
 let mut pending=roots;let mut visited=BTreeSet::new();let mut semantics=BTreeSet::new();let mut topology=BTreeSet::new();let mut dependencies=BTreeSet::from([s.source.clone()]);
 let mut corrections=BTreeSet::new();let mut transitions=BTreeSet::new();let mut contrary=BTreeSet::new();let mut revision=false;let mut alternatives=0usize;
 let mut work=grant["work"].as_u64().unwrap_or(0)/48;let mut remaining_bytes=grant["memoryBytes"].as_u64().unwrap_or(0)/128;let mut deferred=false;
 while let Some(id)=pending.pop(){stop(c)?;if work==0||remaining_bytes<512{deferred=true;break;}work-=1;if !visited.insert(id.clone()){continue;}
  let Some(n)=g.expressions.get(&id)else{continue;};
  let pins=n.source_pins.iter().filter_map(|r|g.sources.get(r)).map(|r|r.root.as_str()).collect::<BTreeSet<_>>();
  if pins.is_empty()||pins.iter().any(|r|!live.roots.contains(*r)){continue;}
  if matches!(n.qualification,Qualification::CompetingInterpretation|Qualification::Unresolved){alternatives+=1;continue;}
  dependencies.extend(pins.iter().map(|r|(*r).to_owned()));
  let previous_feature_count=semantics.len().saturating_add(topology.len());let shape=match &n.expression{
   Expression::Atom{atom,..}=>{semantics.extend(atom_pattern(atom));json!(["atom",atom.predicate,atom.arguments.len(),atom.negative])},
   Expression::SourceRole{predicate,roles,..}=>{
    let mut role_types=Vec::new();for role in roles{if let Some(term)=g.terms.get(&role.term){match &term.term{
     TermKind::Concept{namespace,identity}=>{semantics.insert(hash(&json!(["native-concept",namespace,identity])));semantics.insert(hash(&json!(["native-source-role-concept",predicate,role.role,namespace,identity])));role_types.push(json!([role.role,"concept"]));},
     TermKind::Entity{canonical}=>{if canonical.is_string(){semantics.insert(hash(&json!(["native-entity",canonical])));}role_types.push(json!([role.role,"entity"]));},
     _=>role_types.push(json!([role.role,"other"]))
    }}}
    // Role relation without literal identity is only structural transfer.
    json!(["source-role",predicate,role_types])
   },
   Expression::Speech{force,..}=>{revision|=*force==SpeechForce::Correct;json!(["speech-force",force])},
   Expression::Conditional{necessary_only,..}=>json!(["conditional",necessary_only]),
   Expression::Hypothetical{replace_opposites,..}=>json!(["hypothetical",replace_opposites]),
   Expression::Quantified{operator,outer_negative,..}=>json!(["quantified",operator,outer_negative]),
   Expression::Modal{forces,negation_scopes,..}=>json!(["modal",forces,negation_scopes.len()]),
   Expression::Goal{conditions,constraints,..}=>json!(["goal",conditions.len(),constraints.len()]),
   Expression::Temporal{relation,..}=>json!(["temporal",relation]),
   Expression::Causal{causes,reported_only,..}=>json!(["causal",causes.len(),reported_only]),
   Expression::QueryScope{class_constraints,..}=>json!(["query-scope",class_constraints.len()]),
   Expression::All{children}=>json!(["all",children.len()]),Expression::Any{children}=>json!(["any",children.len()]),Expression::Not{..}=>json!(["not"]),
   Expression::Attributed{..}=>json!(["attributed"]),Expression::Answer{..}=>json!(["answer"]),
   Expression::RoleEquivalence{source_disjoint_qualified,..}=>json!(["role-equivalence",source_disjoint_qualified]),
   Expression::SourceObservation{modality,..}=>json!(["source-observation",modality]),Expression::Unresolved{..}=>continue,
  };
  topology.insert(hash(&shape));
  for term in n.expression.terms(){if work==0{deferred=true;break;}work-=1;if let Some(t)=g.terms.get(term){if let TermKind::Concept{namespace,identity}=&t.term{semantics.insert(hash(&json!(["native-concept",namespace,identity])));}}}
  remaining_bytes=remaining_bytes.saturating_sub(128u64.saturating_add((semantics.len().saturating_add(topology.len()).saturating_sub(previous_feature_count)as u64).saturating_mul(192)));
  pending.extend(n.expression.children().into_iter().map(str::to_owned));
 }
 // Context links are directional proof of actual prior semantic continuity.
 // Do not infer relation or revision from a repeated entity/string alone.
 for edge in &g.context_links{stop(c)?;if work==0{deferred=true;break;}work-=1;
  if !visited.contains(&edge.from)&&!visited.contains(&edge.to){continue;}
  let other=if visited.contains(&edge.from){&edge.to}else{&edge.from};let Some(n)=g.expressions.get(other)else{continue;};
  if edge.source_pins.iter().any(|id|g.sources.get(id).is_none_or(|p|!live.roots.contains(&p.root))){continue;}
  let roots=n.source_pins.iter().filter_map(|id|g.sources.get(id)).filter(|p|p.modality==Modality::OwnerUtterance&&p.root!=s.source&&live.roots.contains(&p.root)).map(|p|p.root.clone()).collect::<BTreeSet<_>>();
  if roots.is_empty(){continue;}
  match edge.kind{ContextLinkKind::ExplicitCorrection=>{revision=true;corrections.extend(roots.iter().cloned());},ContextLinkKind::ContraryEvidence=>{contrary.extend(roots.iter().cloned());},ContextLinkKind::ExactSemanticContent|ContextLinkKind::TemporalContinuation|ContextLinkKind::DerivedFrom=>{transitions.extend(roots.iter().cloned());},_=>continue}
  dependencies.extend(roots);dependencies.extend(edge.source_pins.iter().filter_map(|id|g.sources.get(id)).map(|p|p.root.clone()));
 }
 Ok(json!({"actualSemanticFeatureIdentities":semantics,"actualOperatorTopologyFeatureIdentities":topology,"actualOriginalSemanticContextSourceRoots":dependencies,"actualExactCorrectedPriorOwnerSources":corrections,"actualExactContraryPriorOwnerSources":contrary,"actualIndependentPriorContextContinuationSources":transitions,"actualAdmittedCurrentCorrectiveStance":revision,"actualCompetingOrUnresolvedExpressionCount":alternatives,"actualSemanticProjectionDeferredOrIncomplete":deferred,"actualMeaningGraphFeatureCount":visited.len(),"worldFactOrOwnerEmotionInferred":false}))
}
fn role_similarity(a:&BTreeSet<String>,b:&BTreeSet<String>)->f64{let n=a.union(b).count();if n==0{0.}else{a.intersection(b).count()as f64/n as f64}}
/// Adapt only from independently retained, actually comparable semantic
/// experiences. No floor term transfers unrelated contexts or stale revised
/// premises. Character-source relevance is limited to actual admitted roles.
pub(super) fn continuity(s:&Interaction,live:&Live,prior:&[Value],profile:&Value,metrics:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let context=match graph_role_context(s,live,grant,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>Value::Null};
 let roles=strings(&context["actualSemanticFeatureIdentities"]);let shape=strings(&context["actualOperatorTopologyFeatureIdentities"]);let revised=strings(&context["actualExactCorrectedPriorOwnerSources"]);let contrary=strings(&context["actualExactContraryPriorOwnerSources"]);let carried=strings(&context["actualIndependentPriorContextContinuationSources"]);
 let identity=&profile["actualEmbodiedProfileIdentity"];let mut total=0.;let mut engage=0.;let mut reserve=0.;let mut seen=BTreeSet::new();let mut supports=Vec::new();let mut dependency_roots=strings(&context["actualOriginalSemanticContextSourceRoots"]);dependency_roots.insert(s.source.clone());let mut observed_context_mass=0f64;let mut strongest_relevance=0f64;let mut work=grant["work"].as_u64().unwrap_or(0)/64;
 for (age,row) in prior.iter().rev().enumerate(){stop(c)?;if work==0{break;}work-=1;let Some(source)=row["originalUtteranceSource"].as_str()else{continue;};
  if row["actualEmbodiedProfileIdentity"]!=*identity||source==s.source||!seen.insert(source.to_owned())||revised.contains(source)||contrary.contains(source)||!strings(&row["actualSourceRoots"]).is_disjoint(&revised)||!strings(&row["actualSourceRoots"]).is_disjoint(&contrary){continue;}
  let old=&row["actualSharedSemanticExpressiveContext"];let same=carried.contains(source);let overlap=role_similarity(&roles,&strings(&old["actualSemanticFeatureIdentities"]));let structure=role_similarity(&shape,&strings(&old["actualOperatorTopologyFeatureIdentities"]));
  if !same&&overlap==0.{continue;}let previous=&row["actualCognitiveAppraisal"];
  let Some((e,u))=previous["evidenceSeekingEngagement"].as_f64().zip(previous["sourceUncertainty"].as_f64()).filter(|(e,u)|(0.0..=1.0).contains(e)&&(0.0..=1.0).contains(u))else{continue;};
  let weight=if same{1.}else{overlap*(0.5+0.5*structure)};strongest_relevance=strongest_relevance.max(weight);let weight=weight/(1.+age as f64*0.08);total+=weight;engage+=weight*e;reserve+=weight*u;if same{observed_context_mass+=weight;}
  dependency_roots.extend(strings(&row["actualSourceRoots"]));supports.push(json!({"actualPriorPresenceObservationIdentity":row["actualPresenceObservationIdentity"],"actualPriorOwnerSource":source,"actualSemanticRoleOverlap":overlap,"actualOperatorTopologyOverlap":structure,"actualIndependentNativeContextLink":same,"actualCurrentInfluenceWeight":weight}));
 }
 let character_overlap=role_similarity(&roles,&strings(&profile["actualCharacterSemanticRoleTerms"]));
 let current=|key:&str|metrics[key].as_f64().unwrap_or(0.5).clamp(0.,1.);let revision=context["actualAdmittedCurrentCorrectiveStance"]==true;let uncertainty=current("sourceUncertainty");let confidence=if context["actualSemanticProjectionDeferredOrIncomplete"]==true||context.is_null(){0.}else{1.};
 let novelty=if context.is_null()||roles.is_empty()&&carried.is_empty(){current("sourceNovelty")}else{1.-strongest_relevance};let transfer=confidence*total/(1.+total)*(1.-novelty)*if revision{0.25}else{1.};
 let past_engagement=if total>0.{engage/total}else{current("evidenceSeekingEngagement")};let past_reserve=if total>0.{reserve/total}else{uncertainty};
 let engagement=current("evidenceSeekingEngagement")*(1.-transfer)+past_engagement*transfer;let precision=(uncertainty*(1.-transfer)+past_reserve*transfer).max(if context["actualCompetingOrUnresolvedExpressionCount"].as_u64().unwrap_or(0)>0{uncertainty}else{0.});
 let engagement=(engagement+(1.-engagement)*character_overlap*0.2).clamp(0.,1.);
 Ok(json!({"actualEmbodiedProfileIdentity":identity,"actualOriginalRolePattern":roles,"actualSharedSemanticExpressiveContext":context,"actualOriginalSemanticInfluenceSourceRoots":dependency_roots,"actualIndependentPriorExperienceInfluences":supports,"actualExpressiveContinuityEngagement":engagement,"actualExpressiveContinuityReserve":precision,"actualEffectiveExperienceMass":total,"actualContextLinkedExperienceMass":observed_context_mass,"actualNativeSemanticContextNovelty":novelty,"actualCurrentRevisionRequiresExpressiveReorientation":revision,"actualCurrentCharacterSemanticRelevance":character_overlap,"actualHistoryTransferWeight":transfer,"historicalStyleNotCurrentTruthOrOwnerIntent":true,"externalEffectsAuthorized":false}))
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
