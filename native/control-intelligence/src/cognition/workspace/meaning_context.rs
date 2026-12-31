//! Actual workspace acquisition/evaluation adapter for the unified native
//! meaning graph. The original source admission remains authoritative;
//! the canonical graph supplies the incumbent native proof/planning inputs
//! and stores exact source-backed discourse, not another world fact store.
use super::*;
use semantic::meaning_graph::{Admission,ContextLinkKind,ContextScope,Expression,MeaningGraph,Modality,ProofRequest,Qualification,ScopeMode,SourcePin,SourceRole,SpeechForce,TermKind,TruthSupport,TypeConstraint};

const CURRENT:&str="nativeCurrentMeaningGraph";
const SOURCE_RULE_BANK:&str="nativeSourceQualifiedRuleBank";
const CONTEXT:&str="sourceNativeSemanticMeaningContext";
const CURRENT_SCHEMA:&str="asterion.control.native-current-meaning/1";
const RETAINED_SCHEMA:&str="asterion.control.retained-native-meaning/1";
fn graph_budget(s:&Interaction)->u64{let memory=if s.meaning_memory_grant==0{64<<20}else{s.meaning_memory_grant};memory/16}
fn graph_for(s:&Interaction)->Result<MeaningGraph,String>{let mut graph=MeaningGraph::default();graph.set_resource_budget(graph_budget(s))?;Ok(graph)}
fn hash(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn seal_digest(v:&Value)->Result<String,String>{let mut body=v.clone();if let Some(row)=body.as_object_mut(){row.remove("digest");}digest("control.workspace.meaning-context",&body)}
fn seal(mut v:Value)->Result<Value,String>{v["digest"]=json!(seal_digest(&v)?);Ok(v)}
fn valid(v:&Value,schema:&str)->bool{v["schema"]==schema&&v["digest"].as_str()==seal_digest(v).ok().as_deref()}
fn transient_owner(source:&str)->bool{source.strip_prefix("transient:").is_some_and(|id|id.len()==64&&id.bytes().all(|c|c.is_ascii_hexdigit()))}
/// Same common semantic graph, but only inside the actual authenticated
/// foreground Elysium packet lease. Never change registered_utterance:
/// durable learning, owner authority and persistent memory remain separate.
pub(super) fn ephemeral_elysium_context(s:&Interaction)->Option<&str>{
 if !transient_owner(&s.source){return None;}
 s.evidence.source_packet_lease().filter(|v|v.starts_with("elysium-screen:"))
}
/// For independently validated original owner graph pins only. A transient
/// reference is eligible exclusively within the currently active graph lease.
pub(super) fn contextual_owner_source(s:&Interaction,source:&str)->bool{
 if ephemeral_elysium_context(s).is_some(){transient_owner(source)}else{registered_utterance(source)}
}
fn record_scope_current(s:&Interaction,row:&Value)->bool{
 let graph=&row["graph"];let owners=graph["sources"].as_object().into_iter().flatten().filter(|(_,r)|r["modality"]=="owner-utterance").filter_map(|(_,r)|r["root"].as_str()).collect::<Vec<_>>();
 if let Some(lease)=row["actualEphemeralElysiumSourcePacketLease"].as_str(){
  if row["actualEphemeralElysiumContextOnly"]!=true||!lease.starts_with("elysium-screen:")||!evidence::packet_scope_current(lease)||owners.iter().any(|r|!transient_owner(r)){return false;}
  if ephemeral_elysium_context(s)==Some(lease){return true;}
  // Prefix observers can read the original graph only while the host's
  // exact allowed source roots and original native packet lease remain live.
  // This route is an isolated, read-only acoustic projection, not admission.
  let Some(generation)=evidence::packet_scope_generation(lease)else{return false;};
  return s.source.starts_with("acoustic-preview:")&&!s.acoustic_context_preview_roots.is_empty()&&
   graph["sources"].as_object().into_iter().flatten().filter_map(|(_,r)|r["root"].as_str())
    .chain(graph["expressions"].as_object().into_iter().flatten().flat_map(|(_,n)|n["proofReferences"].as_array().into_iter().flatten().flat_map(|r|r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str))))
    .chain(row["activeContextDeferredSources"].as_array().into_iter().flatten().filter_map(|r|r["originalSource"]["root"].as_str()))
    .all(|r|s.acoustic_context_preview_roots.contains(r)&&evidence::packet_source_allowed(lease,generation,r));
 }
 // Never admit a lease-local owner graph to the durable context path, or
 // import a persistent conversation into an Elysium foreground lease.
 ephemeral_elysium_context(s).is_none()&&!owners.iter().any(|r|transient_owner(r))
}
fn exact_context_graph_hash(v:&Value)->Result<String,String>{
 use sha2::{Digest,Sha256};struct Sink(Sha256);impl std::io::Write for Sink{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
 let mut sink=Sink(Sha256::new());serde_json::to_writer(&mut sink,v).map_err(|e|e.to_string())?;Ok(format!("{:x}",sink.0.finalize()))
}
fn seal_context(s:&Interaction,mut row:Value)->Result<Value,String>{
 if let Some(lease)=ephemeral_elysium_context(s){
  row["actualEphemeralElysiumSourcePacketLease"]=json!(lease);row["actualEphemeralElysiumContextOnly"]=json!(true);
  // The host may bind the exact pre-interruption original context without
  // copying a second graph or inferring the earlier utterance's meaning.
  if row["schema"]==RETAINED_SCHEMA{row["actualExactNativeRetainedGraphSha256"]=json!(exact_context_graph_hash(&row["graph"])?);}
 }
 seal(row)
}
fn semantic_position(s:&Interaction)->u64{
 let row=&s.discourse[CONTEXT];let prior=row["lastSemanticTurnPosition"].as_u64().unwrap_or(0);
 if row["lastOriginalOwnerSource"]==s.source&&prior>0{prior}else{prior.saturating_add(1)}
}
pub(super) fn project_identity(s:&Interaction)->Option<String>{
 if s.source.starts_with("acoustic-preview:"){return s.acoustic_context_preview_project.clone();}
 if s.project_intent_continuity.is_object(){for k in ["projectId","projectIdentity","projectScopeIdentity","scopeIdentity"]{if let Some(v)=s.project_intent_continuity[k].as_str().filter(|v|!v.is_empty()){return Some(v.to_owned());}}
  // The actual authenticated Android project continuity intake provides
  // the existing project name under this exact schema. It identifies
  // context, never a new authority or broader source permission.
  if s.project_intent_continuity["schema"]=="asterion.control.project-work-intent-context/1"&&s.project_intent_continuity["externalEffectsAuthorized"]==false{if let Some(v)=s.project_intent_continuity["project"].as_str().filter(|v|!v.is_empty()){return Some(v.to_owned());}}
 }
 None
}
fn owner_pin(s:&Interaction,span:Option<[u64;2]>)->SourcePin{
 SourcePin{root:s.source.clone(),modality:Modality::OwnerUtterance,sha256:Some(hash(&s.text)),sha256_kind:Some("original-utterance-bytes".into()),scope_digest:None,original_byte_span:span.or_else(||(!s.text.is_empty()).then_some([s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)])),original_time_interval_us:None,model_revision:s.model["revision"].as_str().map(str::to_owned),receipt_digest:None}
}
fn scope(s:&Interaction,mode:ScopeMode,source:&str,binder:&str,lang:&str,time:Option<i64>)->Result<ContextScope,String>{
 let project=project_identity(s);let identity=if mode==ScopeMode::NativeContext{digest("control.meaning.native-context",&json!([project,"retained-native-world"]))?}else{digest("control.meaning.source-context",&json!([project,source,mode]))?};
 Ok(ContextScope{mode:mode.clone(),identity,original_source:if mode==ScopeMode::NativeContext{None}else{Some(source.into())},project_identity:project,language:Some(lang.into()),time,binding_scope:Some(binder.into())})
}
fn qualification(act:&str,mode:&ScopeMode)->Qualification{
 match mode{ScopeMode::Hypothetical=>Qualification::Hypothetical,ScopeMode::Desired=>Qualification::Desired,ScopeMode::SourceAttributed|ScopeMode::Reported=>Qualification::SourceAttributed,ScopeMode::Observation=>Qualification::ObservedSourceMeasurement,ScopeMode::Unresolved=>Qualification::Unresolved,_=>if act=="assert"{Qualification::ExplicitOwnerStatement}else{Qualification::NativeAdmittedMeaning}}
}
fn force(act:&str,meaning:&Value)->SpeechForce{match act{
 "source-proposition-discourse-query" if meaning["actualOriginalContextOperation"]["operation"]=="compare"=>SpeechForce::Compare,
 "source-proposition-discourse-query" if matches!(meaning["actualOriginalContextOperation"]["operation"].as_str(),Some("explain"|"consequence"))=>SpeechForce::Explain,
 "assert"|"rule"|"source-composed-conditional-declaration"=>SpeechForce::Assert,"query"|"topic-summary"|"source-typed-role-query"|"source-meaning-invariant-query"|"source-composed-scope-query"|"source-proposition-discourse-query"|"source-event-relation-query"=>if meaning["explain"]==true{SpeechForce::Explain}else{SpeechForce::Question},
 "count-query"=>SpeechForce::Count,"alternative-query"=>SpeechForce::Alternative,"goal"|"source-conditional-goal-assessment"=>SpeechForce::Goal,"goal-deliberation"=>SpeechForce::Plan,"counterfactual-query"|"causal-query"|"source-grounded-document-explanation"=>SpeechForce::Explain,
 "source-modal-conversation"=>if meaning["modalReading"]["originalQuestion"]==true{SpeechForce::Question}else{SpeechForce::Report},
 "source-context-comparison"|"judgment-comparison"=>SpeechForce::Compare,"communication-preference"|"owner-reported-state"=>SpeechForce::Report,_=>SpeechForce::Other,
}}
fn expr(g:&mut MeaningGraph,sc:&ContextScope,expression:Expression,q:Qualification,pin:&str)->Result<String,String>{g.add_expression(sc,expression,q,BTreeSet::from([pin.into()]))}
fn actual_atoms(v:&Value)->Option<Vec<Atom>>{let rows=decode::<Vec<Atom>>(v,"native meaning graph atoms").ok()?;(!rows.is_empty()&&rows.iter().all(|a|a.validate(false).is_ok())).then_some(rows)}
fn atoms_expression(g:&mut MeaningGraph,sc:&ContextScope,atoms:&[Atom],q:Qualification,pin:&str)->Result<String,String>{
 let children=atoms.iter().map(|a|g.add_atom(sc,a,pin,q.clone())).collect::<Result<Vec<_>,_>>()?;g.add_conjunction(sc,children,q,pin)
}
fn unresolved(g:&mut MeaningGraph,sc:&ContextScope,value:&Value,pin:&str,reason:&str)->Result<String,String>{expr(g,sc,Expression::Unresolved{original_scope_digest:digest("control.meaning.original-unresolved-scope",value)?,reason:reason.into()},Qualification::Unresolved,pin)}
fn source_role(g:&mut MeaningGraph,sc:&ContextScope,original:&Value,pin:&str,predicate:&str,roles:&[Value],q:Qualification)->Result<String,String>{
 let mut out=vec![];for r in roles.iter(){
  let label=r["originalText"].as_str().or_else(||r["exactParticipantLabel"].as_str()).or_else(||r["actualRoleHead"]["originalText"].as_str()).or_else(||r["surface"].as_str());let Some(label)=label.filter(|v|!v.is_empty())else{continue;};
  let role=r["role"].as_str().or_else(||r["actualRoleHead"]["predictedDependencyRole"].as_str()).or_else(||r["sourceRootRole"].as_str()).unwrap_or("original-source-role").to_owned();
  let term=g.add_term(sc,TermKind::Entity{canonical:json!(label)})?;
  let span=decode::<[u64;2]>(r.get("originalSpan").or_else(||r.get("originalByteSpan")).unwrap_or(&r["actualRoleHead"]["originalSpan"]),"exact role span").ok().filter(|[a,b]|a<b);
  out.push(SourceRole{role,term,original_span:span,span_coordinate:"exact-original-local-structural-source-span".into()});
 }
 if predicate.is_empty(){return unresolved(g,sc,original,pin,"source role predicate unresolved");}
 expr(g,sc,Expression::SourceRole{predicate:predicate.into(),roles:out,original_scope_digest:digest("control.meaning.original-role-scope",original)?},q,pin)
}
fn source_contract(g:&mut MeaningGraph,sc:&ContextScope,contract:&Value,pin:&str)->Result<Option<String>,String>{
 let mut rows=vec![];for row in contract["candidateObligations"].as_array().into_iter().flatten(){
  let Some(predicate)=row["originalPredicate"].as_str()else{continue;};let roles=row["originalArgumentRoles"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  rows.push(source_role(g,sc,row,pin,predicate,roles,Qualification::Unresolved)?);
 }
 if rows.is_empty(){Ok(None)}else{Ok(Some(g.add_conjunction(sc,rows,Qualification::Unresolved,pin)?))}
}
fn quantified(g:&mut MeaningGraph,sc:&ContextScope,row:&Value,pin:&str,q:Qualification)->Result<Option<String>,String>{
 let Some(premises)=actual_atoms(&row["premises"])else{return Ok(None);};let Ok(head)=decode::<Atom>(&row["conclusion"],"native quantified conclusion")else{return Ok(None);};let Some(binder)=row["quantifierScope"]["boundVariable"]["var"].as_str()else{return Ok(None);};
 let mut scope=sc.clone();scope.binding_scope=Some(digest("control.meaning.quantified-binding-scope",&json!([sc.binding_scope,row["quantifierScope"],binder]))?);
 let term=g.add_term(&scope,TermKind::Variable{name:binder.into(),binder:scope.binding_scope.clone().unwrap()})?;
 let restriction=atoms_expression(g,&scope,&premises,q.clone(),pin)?;let conclusion=g.add_atom(&scope,&head,pin,q.clone())?;
 let id=expr(g,&scope,Expression::Quantified{operator:row["quantifier"].as_str().unwrap_or("unresolved").into(),binder:term,restriction,conclusion,outer_negative:row["quantifierScope"]["quantifierOperatorNegated"]==true},q,pin)?;Ok(Some(id))
}
fn composed(g:&mut MeaningGraph,sc:&ContextScope,v:&Value,pin:&str,q:Qualification,depth:usize)->Result<Option<String>,String>{
 let row=match v["kind"].as_str(){
  Some("ground")=>return actual_atoms(&v["atoms"]).map(|a|atoms_expression(g,sc,&a,q,pin)).transpose(),
  Some("quantified")=>return quantified(g,sc,&v["reading"],pin,q),
  Some("event")=>return actual_atoms(&v["atoms"]).map(|a|atoms_expression(g,sc,&a,q,pin)).transpose(),
  Some("all"|"any")=>{let mut children=vec![];for child in v["children"].as_array().into_iter().flatten(){let Some(id)=composed(g,sc,child,pin,q.clone(),depth+1)?else{return Ok(None);};children.push(id);}if children.is_empty(){return Ok(None);}if v["kind"]=="all"{Expression::All{children}}else{Expression::Any{children}}},
  Some("unresolved")=>{
   let root=unresolved(g,sc,v,pin,"original composite operator or dependency meaning remains unresolved")?;
   // Keep independently understood constituents as source-attributed
   // meaning dependencies, not asserted facts or a guessed conjunction.
   for child in v["children"].as_array().into_iter().flatten(){let child_id=match composed(g,sc,child,pin,Qualification::SourceAttributed,depth+1)?{Some(id)=>id,None=>unresolved(g,sc,child,pin,"original composite constituent scope unresolved")?};g.link(&root,&child_id,ContextLinkKind::SourceDependency,BTreeSet::from([pin.into()]))?;}
   return Ok(Some(root));
  },
  Some("not")=>{let Some(child)=composed(g,sc,&v["child"],pin,q.clone(),depth+1)?else{return Ok(None);};Expression::Not{child}},
  Some("given")=>{let Some(guard)=composed(g,sc,&v["guard"],pin,Qualification::Hypothetical,depth+1)?else{return Ok(None);};let Some(consequence)=composed(g,sc,&v["then"],pin,q.clone(),depth+1)?else{return Ok(None);};Expression::Conditional{guard,consequence,source_operator:Some("explicit-hypothetical-guard".into()),necessary_only:false}},
  _=>return Ok(None),
 };Ok(Some(expr(g,sc,row,q,pin)?))
}
fn modal(g:&mut MeaningGraph,sc:&ContextScope,r:&Value,pin:&str,q:Qualification)->Result<Option<String>,String>{
 let forces=r["possibleScopes"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();if forces.is_empty(){return Ok(None);}
 let content=if let Some(atoms)=actual_atoms(&r["contentMeaning"]["atoms"]){atoms_expression(g,sc,&atoms,q.clone(),pin)?}else{
  let mut roles=vec![];for name in ["subjectRole","objectiveRole"]{if r[name].is_object(){let mut role=r[name].clone();role["role"]=json!(name);roles.push(role);}}
  source_role(g,sc,r,pin,r["modalOperator"].as_str().unwrap_or("reported-modality"),&roles,q.clone())?
 };
 let condition=if r["conditionClause"].is_object(){Some(unresolved(g,sc,&r["conditionClause"],pin,"original modal condition requires independent scope interpretation")?)}else if r["conditionClause"].as_array().is_some_and(|v|!v.is_empty()){Some(unresolved(g,sc,&r["conditionClause"],pin,"original modal condition alternatives retained")?)}else{None};
 let negation=r["possibleNegationScopes"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
 Ok(Some(expr(g,sc,Expression::Modal{forces,content,negation_scopes:negation,condition,authority_term:None},q,pin)?))
}
/// A pragmatic transition depends on its actual prior owner source;
/// the new report/preference does not. Retraction can remove the historical
/// edge without invalidating independently admitted present source meaning.
fn pragmatic_context_links(s:&Interaction,g:&mut MeaningGraph,current:&str,sc:&ContextScope,owner_pin:&str,m:&Value)->Result<(),String>{
 let transitions=m["actualPragmaticPreferenceTransitions"].as_array().into_iter().flatten().chain(std::iter::once(&m["actualPragmaticPriorReportTransition"]).filter(|v|v.is_object()));
 for transition in transitions{
  if transition["externalEffectsAuthorized"]!=false{continue;}let prior=&transition["actualPriorOwnerSourcePin"];let Some(source)=prior["actualOriginalOwnerSource"].as_str().filter(|v|registered_utterance(v))else{continue;};let Some(text)=prior["actualOriginalOwnerSourceText"].as_str()else{continue;};let Some(sha)=prior["actualOriginalOwnerSourceSha256"].as_str()else{continue;};if sha!=hash(text)||prior["actualOriginalProjectIdentity"]!=json!(sc.project_identity){continue;}
  let Some([a,b])=decode::<[u64;2]>(&prior["actualOriginalOwnerSourceSpan"],"actual original prior pragmatic source span").ok()else{continue;};if a>=b||b-a!=text.len()as u64||source==s.source&&b>g.sources.get(owner_pin).and_then(|p|p.original_byte_span).map(|p|p[0]).unwrap_or(s.source_text_origin_offset){continue;}
  let Some(language)=prior["actualOriginalLanguage"].as_str()else{continue;};let pin=g.add_source(SourcePin{root:source.into(),modality:Modality::OwnerUtterance,sha256:Some(sha.into()),sha256_kind:Some("original-utterance-bytes".into()),scope_digest:None,original_byte_span:Some([a,b]),original_time_interval_us:None,model_revision:None,receipt_digest:None})?;
  let binder=digest("control.meaning.original-pragmatic-transition-scope",transition)?;let prior_scope=scope(s,ScopeMode::Reported,source,&binder,language,None)?;let mut roles=vec![];
  let preference=transition["actualPreviousCommunicationPreference"].is_object();
  let original_properties=if preference{vec![&transition["actualPreviousCommunicationPreference"]]}else{transition["actualOriginalReportPropertyComparisons"].as_array().into_iter().flatten().map(|r|&r["actualEarlierOwnerReportedProperty"]).collect::<Vec<_>>()};
  for row in original_properties{
   let source_span=if preference{&row["sourcePreferenceSpan"]}else{&row["sourceDescriptorSpan"]};let Some([lo,hi])=decode::<[u64;2]>(source_span,"actual prior pragmatic property span").ok()else{continue;};let Some(raw)=text.get(lo as usize..hi as usize).filter(|v|!v.is_empty())else{continue;};
   if !preference&&row["sourceDescriptor"].as_str()!=Some(raw){continue;}
   let term=g.add_term(&prior_scope,TermKind::Concept{namespace:format!("{language}:original-pragmatic-property"),identity:digest("control.meaning.original-pragmatic-property",&json!([raw,row]))?})?;
   roles.push(SourceRole{role:if preference{"earlier-communication-preference-property".into()}else{"earlier-owner-reported-property".into()},term,original_span:Some([lo,hi]),span_coordinate:"exact-original-local-prior-owner-utterance-source-span".into()});
  }
  if roles.is_empty(){continue;}
  let historical=expr(g,&prior_scope,Expression::SourceRole{predicate:if preference{"native-historical-owner-communication-preference".into()}else{"native-historical-owner-reported-state".into()},roles,original_scope_digest:binder},Qualification::SourceAttributed,&pin)?;
  g.link(current,&historical,ContextLinkKind::TemporalContinuation,BTreeSet::from([owner_pin.into(),pin]))?;
 }Ok(())
}
fn pragmatic_expression(s:&Interaction,g:&mut MeaningGraph,m:&Value,sc:&ContextScope,pin:&str)->Result<Option<String>,String>{
 if m["actualAllOriginalSourceTokensCovered"]!=true||m["originalSource"]!=s.source||m["externalEffectsAuthorized"]!=false{return Ok(None);}
 let Some(operands)=m["actualPragmaticRoleOperands"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};
 let offset=g.sources.get(pin).and_then(|p|p.original_byte_span).map(|[a,_]|a.saturating_sub(s.source_text_origin_offset)).unwrap_or(0);
 let mut roles=vec![];let mut qualifier_roles=vec![];let mut has_owner=false;
 for row in operands{
  let Some(role)=row["role"].as_str().filter(|v|!v.is_empty())else{return Ok(None);};let Some(raw)=row["originalText"].as_str().filter(|v|!v.is_empty())else{return Ok(None);};let Some([a,b])=decode::<[u64;2]>(&row["originalSpan"],"exact original pragmatic source operand").ok()else{return Ok(None);};
  let Some((a,b))=a.checked_add(offset).zip(b.checked_add(offset))else{return Ok(None);};if a>=b||s.text.get(a as usize..b as usize)!=Some(raw){return Ok(None);}
  let evidence=&row["actualOriginalSourceRoleConcept"];let term=if role=="explicit-owner-speaker"{has_owner=true;g.add_term(sc,TermKind::Entity{canonical:json!("i")})?}
   else if role=="explicit-owner-source-qualifier"{g.add_term(sc,TermKind::Literal{value:json!(raw)})?}
   else{g.add_term(sc,TermKind::Concept{namespace:format!("{}:source-pragmatic-role",sc.language.as_deref().unwrap_or("unknown")),identity:digest("control.meaning.source-pragmatic-concept",&json!([role,raw,evidence]))?})?};
  let r=SourceRole{role:role.into(),term,original_span:Some([a,b]),span_coordinate:"exact-original-local-owner-utterance-source-span".into()};if role=="explicit-owner-source-qualifier"{qualifier_roles.push(r.clone());}roles.push(r);
 }
 if !has_owner{return Ok(None);}
 let preference=m["act"]=="communication-preference";let q=if preference&&sc.mode==ScopeMode::Desired{Qualification::Desired}else{Qualification::SourceAttributed};
 let content=expr(g,sc,Expression::SourceRole{predicate:if preference{"native-owner-communication-preference".into()}else{"native-owner-reported-state".into()},roles,original_scope_digest:digest("control.meaning.actual-pragmatic-source-scope",&json!([operands,m["actualPreferenceDimensions"],m["actualPreferenceLifetime"],m["actualOriginalPreferenceTemporalScope"],m["actualReportedStateProperties"],m["qualifiers"],m["actualReportedStateConditional"],m["actualOriginalReportedTemporalScope"]]))?},q.clone(),pin)?;
 pragmatic_context_links(s,g,&content,sc,pin,m)?;
 if preference{return Ok(Some(expr(g,sc,Expression::Modal{forces:vec!["owner-reported-communication-preference".into(),m["actualPreferenceLifetime"].as_str().unwrap_or("current-turn-only").into()],content,negation_scopes:m["actualPreferenceDimensions"].as_array().into_iter().flatten().filter(|r|r["negativePreference"]==true).map(|r|format!("communication-property-span:{}",r["actualOriginalDescriptorSpan"])).collect(),condition:None,authority_term:None},q,pin)?));}
 let condition=if m["actualReportedStateConditional"]==true&&!qualifier_roles.is_empty(){Some(expr(g,sc,Expression::SourceRole{predicate:"native-original-reported-state-condition".into(),roles:qualifier_roles,original_scope_digest:digest("control.meaning.original-pragmatic-qualifier-scope",&m["qualifiers"])?},Qualification::SourceAttributed,pin)?)}else{None};
 let negations=m["actualReportedStateProperties"].as_array().into_iter().flatten().filter(|r|r["negativeReport"]==true).map(|r|format!("owner-reported-property-span:{}",r["sourceDescriptorSpan"])).collect::<Vec<_>>();
 Ok(Some(expr(g,sc,Expression::Modal{forces:vec![if condition.is_some(){"source-reported-conditional-state".into()}else{"source-reported-experience".into()},m["actualOriginalReportedTemporalScope"].as_str().unwrap_or("original-time-unresolved").into()],content,negation_scopes:negations,condition,authority_term:None},q,pin)?))
}
/// Retain the actual owner goal and its independently scoped triggering
/// conditions. Modal force and exception/temporal operators are not ordinary
/// factual rules, and a later reference retains the original owner source.
fn conditional_goal_relation_expression(g:&mut MeaningGraph,sc:&ContextScope,proposal:&Value,parent:u64,child:u64,left:&str,right:&str,pin:&str,q:Qualification)->Result<Option<String>,String>{
 let Some(kind)=proposal["kind"].as_str()else{return Ok(None);};let expression=match kind{
  "subordinate-intended-purpose" if proposal["actionOrMatrixClause"]==parent&&proposal["intendedResultClause"]==child=>Expression::Modal{forces:vec!["owner-intended-purpose-not-observed-effect".into()],content:right.into(),negation_scopes:vec![],condition:Some(left.into()),authority_term:None},
  "subordinate-reported-explanation" if proposal["reportedReasonClause"]==child&&proposal["explainedClause"]==parent=>Expression::Causal{causes:vec![right.into()],result:left.into(),reported_only:true,identification_receipt:None},
  "main-before-subordinate" if proposal["earlierClause"]==parent&&proposal["laterClause"]==child=>Expression::Temporal{relation:"before".into(),left:left.into(),right:right.into()},
  "subordinate-before-main" if proposal["earlierClause"]==child&&proposal["laterClause"]==parent=>Expression::Temporal{relation:"before".into(),left:right.into(),right:left.into()},
  "temporal-overlap"|"temporal-start-boundary"|"temporal-end-boundary"|"possible-temporal-upper-bound" if proposal["matrixClause"]==parent&&proposal["subordinateClause"]==child=>Expression::Temporal{relation:kind.into(),left:left.into(),right:right.into()},
  "reported-result-or-consequence" if proposal["matrixClause"]==parent&&proposal["subordinateClause"]==child=>Expression::Causal{causes:vec![left.into()],result:right.into(),reported_only:true,identification_receipt:None},
  "reported-contrast"|"subordinate-reported-contrast" if proposal["matrixClause"]==parent&&proposal["subordinateClause"]==child=>Expression::Modal{forces:vec!["owner-source-reported-contrast".into()],content:right.into(),negation_scopes:vec![],condition:Some(left.into()),authority_term:None},
  _=>return Ok(None)};Ok(Some(expr(g,sc,expression,q,pin)?))
}
fn conditional_goal_expression(s:&Interaction,g:&mut MeaningGraph,m:&Value,sc:&ContextScope,current_pin:&str)->Result<Option<String>,String>{
 let r=&m["actualOriginalConditionalGoalRecord"];if !dialogue::verified_conditional_goal_record(s,r){return Ok(None);}
 let (Some(source),Some(text),Some(language),Some(offset))=(r["originalSource"].as_str(),r["originalText"].as_str(),r["originalLanguage"].as_str(),r["originalSourceOffset"].as_u64())else{return Ok(None);};
 let reading=&r["conditionalGoalReading"];let Some(atoms)=actual_atoms(&reading["desiredContent"]["atoms"])else{return Ok(None);};
 let binder=digest("control.meaning.original-conditional-goal-binding",&json!([source,r["conditionalGoalIdentity"],reading["originalSourceObligationContract"]]))?;
 let goal_scope=scope(s,ScopeMode::Desired,source,&binder,language,None)?;
 let current_original=source==s.source&&text==s.text&&offset==s.source_text_origin_offset;let pin=if current_original{current_pin.to_owned()}else{g.add_source(SourcePin{root:source.into(),modality:Modality::OwnerUtterance,sha256:Some(hash(text)),sha256_kind:Some("original-utterance-bytes".into()),scope_digest:Some(binder),original_byte_span:Some([offset,offset.saturating_add(text.len() as u64)]),original_time_interval_us:None,model_revision:None,receipt_digest:r["digest"].as_str().map(str::to_owned)})?};
 let target_content=atoms_expression(g,&goal_scope,&atoms,Qualification::Desired,&pin)?;
 let force_unknown=reading["actualVolitionalForceUnresolved"]==true;let negative=reading["matrixNegated"]==true;
 let matrix_content=expr(g,&goal_scope,Expression::Modal{forces:vec![if force_unknown{"owner-volitional-force-unresolved".into()}else if negative{"negative-owner-volitional-content".into()}else{"owner-volitional-content".into()}],content:target_content.clone(),negation_scopes:if negative{vec!["volitional-matrix".into()]}else{vec![]},condition:None,authority_term:None},Qualification::Desired,&pin)?;
 let desired=if force_unknown||negative{matrix_content.clone()}else{target_content.clone()};
 let (Some(matrix),Some(target),Some(guards))=(reading["matrixRoot"].as_u64(),reading["goalRoot"].as_u64(),reading["scopedGuards"].as_array())else{return Ok(None);};let mut nodes=BTreeMap::from([(matrix,matrix_content),(target,target_content)]);let mut relation_pins=BTreeMap::new();
 for row in guards{let Some(root)=row["originalScopeEdge"]["guardClauseRoot"].as_u64()else{return Ok(None);};let Some(atoms)=actual_atoms(&row["content"]["atoms"])else{return Ok(None);};let id=atoms_expression(g,&goal_scope,&atoms,Qualification::Hypothetical,&pin)?;if nodes.insert(root,id).is_some(){return Ok(None);}}
 let relations=reading["actualOriginalAdditionalGoalRelations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 for row in relations{let edge=&row["originalRelationScopeEdge"];let Some(root)=edge["relationClauseRoot"].as_u64()else{return Ok(None);};let mut spans=Vec::new();for t in row["content"]["sourceTokens"].as_array().into_iter().flatten(){let Some((a,b))=t["originalSpan"][0].as_u64().zip(t["originalSpan"][1].as_u64())else{return Ok(None);};if text.get(a as usize..b as usize)!=t["originalText"].as_str(){return Ok(None);}spans.push((a,b));}let Some(a)=spans.iter().map(|(a,_)|*a).min()else{return Ok(None);};let Some(b)=spans.iter().map(|(_,b)|*b).max()else{return Ok(None);};let Some((lo,hi))=offset.checked_add(a).zip(offset.checked_add(b))else{return Ok(None);};let scope_digest=digest("control.meaning.original-owner-goal-relation-clause",&json!([source,edge,row["content"]["sourceTokens"]]))?;let relation_pin=g.add_source(SourcePin{root:source.into(),modality:Modality::OwnerUtterance,sha256:Some(hash(text)),sha256_kind:Some("original-utterance-bytes".into()),scope_digest:Some(scope_digest),original_byte_span:Some([lo,hi]),original_time_interval_us:None,model_revision:None,receipt_digest:r["digest"].as_str().map(str::to_owned)})?;
  let q=match edge["actualUniqueOriginalRelationMeaning"].as_str(){Some("subordinate-intended-purpose")=>Qualification::Desired,Some("subordinate-reported-explanation"|"reported-result-or-consequence"|"reported-contrast"|"subordinate-reported-contrast")=>Qualification::SourceAttributed,Some(_)=>Qualification::Hypothetical,None=>Qualification::CompetingInterpretation};
  let id=if row["content"]["actualOriginalRelationClauseMeaningEstablished"]==true{if let Some(atoms)=actual_atoms(&row["content"]["atoms"]).filter(|a|!a.is_empty()){atoms_expression(g,&goal_scope,&atoms,q,&relation_pin)?}else{unresolved(g,&goal_scope,row,&relation_pin,"original relationship content has no qualified native role")?}}else{unresolved(g,&goal_scope,row,&relation_pin,"original relationship participant or clause meaning unresolved")?};if nodes.insert(root,id).is_some(){return Ok(None);}relation_pins.insert(root,relation_pin);
 }
 let mut conditions=vec![];for row in guards{let edge=&row["originalScopeEdge"];let(Some(child),Some(parent),Some(kind))=(edge["guardClauseRoot"].as_u64(),edge["scopeParent"].as_u64(),edge["conditionKind"].as_str())else{return Ok(None);};let(Some(guard),Some(consequence))=(nodes.get(&child).cloned(),nodes.get(&parent).cloned())else{return Ok(None);};
 let operator=format!("actual-owner-goal-{kind}:{parent}:{child}");
 let condition=if matches!(kind,"sufficient-trigger"|"necessary-condition"){Expression::Conditional{guard,consequence,source_operator:Some(operator),necessary_only:kind=="necessary-condition"}}else{Expression::Modal{forces:vec![operator],content:consequence,negation_scopes:vec![],condition:Some(guard),authority_term:None}};
 conditions.push(expr(g,&goal_scope,condition,Qualification::Hypothetical,&pin)?);}
 let mut constraints=vec![];for row in relations{let edge=&row["originalRelationScopeEdge"];let(Some(parent),Some(child))=(edge["scopeParent"].as_u64(),edge["relationClauseRoot"].as_u64())else{return Ok(None);};let(Some(left),Some(right),Some(relation_pin))=(nodes.get(&parent),nodes.get(&child),relation_pins.get(&child))else{return Ok(None);};let alternatives=edge["actualOriginalRelationScopeAlternatives"].as_array().map(Vec::as_slice).unwrap_or(&[]);let established=edge["actualOriginalRelationMeaningUnresolved"]!=true&&row["content"]["actualOriginalRelationClauseMeaningEstablished"]==true;let mut candidates=Vec::new();
  for proposal in alternatives{let q=if !established{Qualification::CompetingInterpretation}else{match proposal["kind"].as_str(){Some("subordinate-intended-purpose")=>Qualification::Desired,Some("subordinate-reported-explanation"|"reported-result-or-consequence"|"reported-contrast"|"subordinate-reported-contrast")=>Qualification::SourceAttributed,_=>Qualification::Desired}};if let Some(id)=conditional_goal_relation_expression(g,&goal_scope,proposal,parent,child,left,right,relation_pin,q)?{candidates.push(id);}}
  if established&&candidates.len()==1{constraints.extend(candidates);}else{let missing=unresolved(g,&goal_scope,row,relation_pin,"original goal relational direction or participant meaning unresolved")?;constraints.push(missing);if !candidates.is_empty(){let alternatives=if candidates.len()==1{candidates.remove(0)}else{expr(g,&goal_scope,Expression::Any{children:candidates},Qualification::CompetingInterpretation,relation_pin)?};constraints.push(alternatives);}}
 }
 if reading["actualOriginalRelationReadingSelectionUnresolved"]==true{constraints.push(unresolved(g,&goal_scope,&reading["actualCompetingOriginalGoalRelationReadingIdentities"],&pin,"competing original whole owner goal relation readings remain unselected")?);}
 let mut pins=BTreeSet::from([pin.clone()]);pins.extend(relation_pins.into_values());let original=g.add_expression(&goal_scope,Expression::Goal{desired,conditions,constraints},Qualification::Desired,pins)?;
 if current_original{return Ok(Some(original));}
 Ok(Some(expr(g,sc,Expression::Attributed{content:original,attribution:source.into()},Qualification::Desired,current_pin)?))
}

/// A deliberated conjunction is a desired object, rather than a set of
/// new propositions about the current utterance. Preserve independently
/// authored component sources and mark any missing original source scope.
fn deliberated_goal_expression(s:&Interaction,g:&mut MeaningGraph,m:&Value,sc:&ContextScope,current_pin:&str)->Result<Option<String>,String>{
 let Some(rows)=m["goalComponents"].as_array().filter(|r|!r.is_empty())else{return Ok(None);};let Some(goals)=actual_atoms(&m["atoms"])else{return Ok(None);};
 let mut collected=BTreeSet::new();let mut children=vec![];let mut source_pins=BTreeSet::from([current_pin.into()]);let mut admitted_goal_atoms=BTreeMap::<(String,[u64;2],String),(String,String)>::new();
 for row in rows{let Some(atoms)=actual_atoms(&row["atoms"])else{return Ok(None);};collected.extend(atoms.iter().map(Atom::key));
  let Some((source,raw,language,original_span))=dialogue::original_goal_component_source(s,row)else{children.push(unresolved(g,sc,row,current_pin,"original desired component source not currently revalidated")?);continue;};
  let binder=digest("control.meaning.original-deliberated-goal-component",&json!([source,original_span,row["atoms"]]))?;
  let component_scope=scope(s,ScopeMode::Desired,&source,&binder,&language,None)?;
  let pin=if source==s.source&&raw==s.text{g.add_source(owner_pin(s,Some(original_span)))?}else{g.add_source(SourcePin{root:source.clone(),modality:Modality::OwnerUtterance,sha256:Some(hash(&raw)),sha256_kind:Some("original-utterance-bytes".into()),scope_digest:Some(binder),original_byte_span:Some(original_span),original_time_interval_us:None,model_revision:None,receipt_digest:None})?};
  source_pins.insert(pin.clone());let mut component_atoms=Vec::new();for atom in &atoms{let id=g.add_atom(&component_scope,atom,&pin,Qualification::Desired)?;admitted_goal_atoms.insert((source.clone(),original_span,atom.key()),(id.clone(),pin.clone()));component_atoms.push(id);}children.push(g.add_conjunction(&component_scope,component_atoms,Qualification::Desired,&pin)?);
 }
 if collected!=goals.iter().map(Atom::key).collect::<BTreeSet<_>>(){return Ok(None);}
 let desired=g.add_conjunction(sc,children,Qualification::Desired,current_pin)?;let mut constraints=Vec::new();
 if m["actualOriginalRetainedGoalConstraintProjection"].is_object(){if let Some(projection)=dialogue::verified_deliberated_goal_constraint_scope(s,m)?{for row in projection["actualOriginalScopeComponents"].as_array().into_iter().flatten(){let component=&row["actualOriginalGoalScopeSourceComponent"];let Some((source,raw,language,original_span))=dialogue::original_goal_component_source(s,component)else{constraints.push(unresolved(g,sc,row,current_pin,"original desired constraint source no longer revalidated")?);continue;};let binder=digest("control.meaning.original-deliberated-goal-constraint-component",&json!([source,original_span,row["actualExactOriginalOrderedDesiredScope"],row["actualOriginalScopeSourceTextSha256"]]))?;let component_scope=scope(s,ScopeMode::Desired,&source,&binder,&language,None)?;let pin=if source==s.source&&raw==s.text{g.add_source(owner_pin(s,Some(original_span)))?}else{g.add_source(SourcePin{root:source.clone(),modality:Modality::OwnerUtterance,sha256:Some(hash(&raw)),sha256_kind:Some("original-utterance-bytes".into()),scope_digest:Some(binder),original_byte_span:Some(original_span),original_time_interval_us:None,model_revision:None,receipt_digest:None})?};source_pins.insert(pin.clone());let mut ordered=Vec::new();let mut stage_pins=Vec::new();let stages=row["actualIndependentOriginalOrderedMilestoneChain"].as_array().map(Vec::as_slice).unwrap_or(&[]);let original_stages=row["actualExactOriginalOrderedDesiredScope"]["actualOriginalOrderedMilestones"].as_array().map(Vec::as_slice).unwrap_or(&[]);
   for (index,stage) in stages.iter().enumerate(){if let Some(atoms)=actual_atoms(stage){let original=original_stages.get(index).and_then(actual_atoms).unwrap_or_default();let mut ids=Vec::new();let mut exact_pins=BTreeSet::from([pin.clone()]);for atom in &atoms{if original.contains(atom){ids.push(g.add_atom(&component_scope,atom,&pin,Qualification::Desired)?);continue;}let mut corrected=BTreeMap::new();for step in row["actualExactTerminalConditionRevisionWitnesses"].as_array().into_iter().flatten(){let proof=&step["actualExactNativeGoalRoleRevision"];if proof["actualReplacementGoalAtom"]!=json!(atom){continue;}let Some((root,span))=step["actualReplacementGoalComponentSource"].as_str().zip(decode::<[u64;2]>(&step["actualReplacementOriginalGoalComponentSpan"],"exact corrected goal stage source").ok())else{continue;};if let Some((id,pin))=admitted_goal_atoms.get(&(root.to_owned(),span,atom.key())){corrected.insert(id.to_string(),pin.to_string());}}
    if corrected.len()!=1{ids.push(unresolved(g,&component_scope,&json!(atom),&pin,"original corrected desired stage role lacks current exact source pin")?);continue;}if let Some((id,source_pin))=corrected.into_iter().next(){ids.push(id);exact_pins.insert(source_pin);}}
    if !ids.is_empty(){let node=if ids.len()==1{ids[0].clone()}else{g.add_expression(&component_scope,Expression::All{children:ids},Qualification::Desired,exact_pins.clone())?};ordered.push(node);stage_pins.push(exact_pins);}}}
   for (i,pair)in ordered.windows(2).enumerate(){let mut pins=stage_pins[i].clone();pins.extend(stage_pins[i+1].iter().cloned());constraints.push(g.add_expression(&component_scope,Expression::Temporal{relation:"before".into(),left:pair[0].clone(),right:pair[1].clone()},Qualification::Desired,pins)?);}
   for invariant in projection["actualOriginalProtectedConstraintScopes"].as_array().into_iter().flatten().filter(|r|r["originalSource"]==source){if let Some(atoms)=actual_atoms(&json!([invariant["atom"]])){let invariant=atoms_expression(g,&component_scope,&atoms,Qualification::Desired,&pin)?;let mut pins=BTreeSet::from([pin.clone()]);let outcome=if let Some(last)=ordered.last(){if let Some(stage)=stage_pins.last(){pins.extend(stage.iter().cloned());}last.clone()}else if let Some(atoms)=actual_atoms(&row["actualEffectiveOriginalComponentDesiredConditions"]){let expected=atoms.len();let mut ids=Vec::new();for atom in atoms{let key=atom.key();let matches=admitted_goal_atoms.iter().filter(|((_,_,k),_)|k==&key).map(|(_,v)|v).collect::<Vec<_>>();if let [(id,pin)]=matches.as_slice(){ids.push(id.to_string());pins.insert(pin.to_string());}}if ids.len()!=expected||ids.is_empty(){unresolved(g,&component_scope,row,&pin,"current effective desired invariant target not completely and uniquely source-bound")?}else if ids.len()==1{ids[0].clone()}else{g.add_expression(&component_scope,Expression::All{children:ids},Qualification::Desired,pins.clone())?}}else{unresolved(g,&component_scope,row,&pin,"effective invariant target scope unresolved")?};constraints.push(g.add_expression(&component_scope,Expression::Temporal{relation:"throughout".into(),left:invariant,right:outcome},Qualification::Desired,pins)?);}}
   if row["actualOriginalOrderedScopeTerminalRevisionUnresolved"]==true||row["actualOriginalOrderedScopeIndependentSourceProofUnresolved"]==true||row["actualOriginalContinuousConstraintScopeUnresolved"]==true{constraints.push(unresolved(g,&component_scope,row,&pin,"unresolved original desired temporal or continuous constraint")?);}
  }}else{constraints.push(unresolved(g,sc,&m["actualOriginalRetainedGoalConstraintProjection"],current_pin,"original retained desired constraint graph did not revalidate")?);}}
 Ok(Some(g.add_expression(sc,Expression::Goal{desired,conditions:vec![],constraints},Qualification::Desired,source_pins)?))
}
/// A topic inquiry is a typed read-only speech object, not a world atom.
/// Its exact original entity occurrence or competing lexical concepts and
/// contextual source dependencies participate in the common meaning graph.
fn native_topic_expression(s:&Interaction,g:&mut MeaningGraph,m:&Value,sc:&ContextScope,pin:&str)->Result<Vec<String>,String>{
 let row=&m["actualNativeTopicInquiry"];if !row.is_object()||row["actualOriginalSource"]!=s.source||row["actualOpenInformationRequestNotExternalCommunication"]!=true||m["externalEffectsAuthorized"]!=false||row["actualExactContextualTopic"]!=m["topic"]||row["actualOriginalOperationProof"]["actualPrimarySourceRequestForceEstablished"]!=true{return Ok(vec![]);}
 let Some(source)=g.sources.get(pin)else{return Ok(vec![]);};let Some([a,b])=source.original_byte_span else{return Ok(vec![]);};let Some((lo,hi))=a.checked_sub(s.source_text_origin_offset).zip(b.checked_sub(s.source_text_origin_offset))else{return Ok(vec![]);};let Some(text)=s.text.get(lo as usize..hi as usize)else{return Ok(vec![]);};if row["actualOriginalSourceTextSha256"]!=hash(text){return Ok(vec![]);}
 let topic_span=decode::<[u64;2]>(&m["topicSourceSpan"],"original native topic role span")?;if text.get(topic_span[0]as usize..topic_span[1]as usize)!=row["actualOriginalTopicSourceText"].as_str(){return Ok(vec![]);}let contract=&m["sourceObligationContract"];let Some(tokens)=contract["sourceTokens"].as_array()else{return Ok(vec![]);};let covered=decode::<BTreeSet<u64>>(&row["actualAllOriginalSourceTokensCovered"],"original topic token identities")?;if contract["originalSha256"]!=hash(text)||covered.len()!=tokens.len()||tokens.iter().any(|t|t["tokenId"].as_u64().is_none_or(|id|!covered.contains(&id))||t["originalSpan"][0].as_u64().zip(t["originalSpan"][1].as_u64()).and_then(|(x,y)|text.get(x as usize..y as usize))!=t["originalText"].as_str()){return Ok(vec![]);}
 let identity=digest("control.meaning.native-original-topic-inquiry",row)?;let mut pins=BTreeSet::from([pin.into()]);for root in dialogue::topic_reference_sources(m){if root==s.source{continue;}pins.insert(g.add_source(SourcePin{root,modality:Modality::LearnedSource,sha256:None,sha256_kind:None,scope_digest:Some(identity.clone()),original_byte_span:None,original_time_interval_us:None,model_revision:None,receipt_digest:Some(identity.clone())})?);}
 if row["actualNativeTopicIdentityKind"]=="source-contextual-entity"{let Some(entity)=m["topic"].as_str().filter(|v|!v.is_empty())else{return Ok(vec![]);};let term=g.add_term(sc,TermKind::Entity{canonical:json!(entity)})?;return Ok(vec![g.add_expression(sc,Expression::SourceRole{predicate:"native-open-topic-inquiry".into(),roles:vec![SourceRole{role:"actual-contextual-topic-entity".into(),term,original_span:Some(topic_span),span_coordinate:"exact-original-local-structural-source-span".into()}],original_scope_digest:identity},Qualification::NativeAdmittedMeaning,pins)?]);}
 if row["actualNativeTopicIdentityKind"]!="source-lexical-concept"{return Ok(vec![]);}let evidence=&m["topicReferenceEvidence"];if evidence["actualTopicIsLexicalConceptNotEntity"]!=true||evidence["actualNoWorldFactsAsserted"]!=true{return Ok(vec![]);}let concepts=evidence["actualWholeOriginalTopicLexicalConceptCandidates"].as_array().ok_or("E_SCOPE: original lexical topic alternatives")?;let mut out=vec![];for candidate in concepts{let original=&candidate["actualOriginalSourceConcept"];let(Some(synset),Some(sha))=(original["synset"].as_str(),original["originalSynsetFileSha256"].as_str())else{continue;};if original["sourceRoot"]!=control_language_structure::lexical_knowledge::SOURCE_ROOT||!sha.bytes().all(|v|v.is_ascii_hexdigit())||sha.len()!=64||candidate["actualSourceConceptNotEntityIdentity"]!=true{continue;}let mut exact=pins.clone();let receipt=digest("control.meaning.actual-original-topic-lexical-concept",candidate)?;exact.insert(g.add_source(SourcePin{root:control_language_structure::lexical_knowledge::SOURCE_ROOT.into(),modality:Modality::LearnedSource,sha256:Some(sha.into()),sha256_kind:Some("original-lexical-synset-source-file".into()),scope_digest:Some(identity.clone()),original_byte_span:None,original_time_interval_us:None,model_revision:None,receipt_digest:Some(receipt.clone())})?);let term=g.add_term(sc,TermKind::Concept{namespace:"original-source-lexical-concept".into(),identity:synset.into()})?;out.push(g.add_expression(sc,Expression::SourceRole{predicate:"native-open-lexical-topic-inquiry".into(),roles:vec![SourceRole{role:"actual-original-topic-concept-sense".into(),term,original_span:Some(topic_span),span_coordinate:"exact-original-local-structural-source-span".into()}],original_scope_digest:receipt},if evidence["actualUniqueSourceSenseEstablished"]==true{Qualification::NativeAdmittedMeaning}else{Qualification::CompetingInterpretation},exact)?);}
 Ok(out)
}
fn meaning_roots(s:&Interaction,g:&mut MeaningGraph,m:&Value,sc:&ContextScope,pin:&str,depth:usize)->Result<Vec<String>,String>{
 let act=m["act"].as_str().unwrap_or("");let q=qualification(act,&sc.mode);let mut contents=vec![];
 match act{
  "topic-summary" if m["actualNativeTopicInquiry"].is_object()=>{contents.extend(native_topic_expression(s,g,m,sc,pin)?);},
  "communication-preference"|"owner-reported-state"=>{if let Some(id)=pragmatic_expression(s,g,m,sc,pin)?{contents.push(id);}},
  "formal-computation" if m["composition"]=="native-exact-formal-discourse/1"=>{if let Some(intent)=super::formal_discourse::validated_intent(s)?{let primary=canonical_formal_intent(s,g,sc,pin,&intent)?;contents.push(primary);}},
  "source-proposition-discourse-query" if m["actualOriginalContextOperation"]["operation"]=="compare"=>{let mut roles=vec![];for row in m["actualIndirectContrastRoleContexts"].as_array().into_iter().flatten(){let Some((a,b))=row["originalMentionSpan"][0].as_u64().zip(row["originalMentionSpan"][1].as_u64())else{continue;};if s.text.get(a as usize..b as usize)!=row["originalMention"].as_str(){continue;}let Some(entity)=row["actualCanonicalSourceEntity"].as_str()else{continue;};roles.push(json!({"role":"comparison-operand","exactParticipantLabel":entity,"originalSpan":[a,b]}));}if roles.len()>=2{contents.push(source_role(g,sc,&m["actualOriginalContextOperation"],pin,"compare-contextual-source-roles",&roles,q.clone())?);}},
  "source-proposition-discourse-query" if m["actualResumableContextualProofAgenda"]==true=>{
   let mut original=vec![];for group in m["actualRetainedPropositionGroups"].as_array().into_iter().flatten(){let Some((source,pin,atoms,time))=contextual_source_group(s,g,group)?else{continue;};let binder=digest("control.meaning.original-contextual-proposition-cohort",group)?;let original_scope=scope(s,ScopeMode::SourceAttributed,&source,&binder,&s.language,time)?;original.push(atoms_expression(g,&original_scope,&atoms,Qualification::SourceAttributed,&pin)?);}
   if !original.is_empty(){contents.push(g.add_conjunction(sc,original,Qualification::SourceAttributed,pin)?);}
  },
  "source-owner-lexical-definition"=>{if let Some(id)=owner_definition_expression(s,g,&m["ownerLexicalMeaning"])?{contents.push(id);}},
  "rule"=>{if let(Some(premises),Ok(head))=(actual_atoms(&m["premises"]),decode::<Atom>(&m["conclusion"],"native rule conclusion")){let guard=atoms_expression(g,sc,&premises,Qualification::Hypothetical,pin)?;let conclusion=g.add_atom(sc,&head,pin,q.clone())?;contents.push(expr(g,sc,Expression::Conditional{guard,consequence:conclusion,source_operator:Some("native-admitted-rule".into()),necessary_only:false},q.clone(),pin)?);}},
  "scoped-quantified-query"=>for row in m["readings"].as_array().into_iter().flatten(){if let Some(id)=quantified(g,sc,row,pin,q.clone())?{contents.push(id);}},
  "source-composed-scope-query"|"source-composed-conditional-declaration"=>for row in m["actualOriginalScopes"].as_array().into_iter().flatten(){if let Some(id)=composed(g,sc,row,pin,q.clone(),0)?{contents.push(id);}},
  "source-modal-conversation"=>{if let Some(id)=modal(g,sc,&m["modalReading"],pin,q.clone())?{contents.push(id);}},
  "counterfactual-query"=>{if let Some(b)=actual_atoms(&m["atoms"]){
   let assumptions=actual_atoms(&m["assumptions"]).map(|a|atoms_expression(g,sc,&a,Qualification::Hypothetical,pin)).transpose()?;
   let retract=actual_atoms(&m["retract"]).map(|a|atoms_expression(g,sc,&a,Qualification::Hypothetical,pin)).transpose()?;
   let mut purposes=vec![];for row in m["conversationPurposes"].as_array().into_iter().flatten(){if let Some(atoms)=actual_atoms(&row["query"]){purposes.push(atoms_expression(g,sc,&atoms,Qualification::NativeAdmittedMeaning,pin)?);}}
   if assumptions.is_some()||retract.is_some(){let target=atoms_expression(g,sc,&b,q.clone(),pin)?;contents.push(expr(g,sc,Expression::Hypothetical{assumptions,retract,query:target,replace_opposites:m["replaceOpposites"]==true,query_excluded:m.get("queryExcluded").filter(|v|!v.is_null()).cloned(),purpose_queries:purposes},q.clone(),pin)?);}}},
  "goal-deliberation"=>{if let Some(id)=deliberated_goal_expression(s,g,m,sc,pin)?{contents.push(id);}},
  "source-conditional-goal-assessment"=>{if let Some(id)=conditional_goal_expression(s,g,m,sc,pin)?{contents.push(id);}},
  "goal"=>{if let Some(atoms)=actual_atoms(&m["atoms"]){let desired=atoms_expression(g,sc,&atoms,Qualification::Desired,pin)?;let mut constraints=vec![];for row in m["orderedMilestones"].as_array().into_iter().flatten(){if let Some(atoms)=actual_atoms(row){constraints.push(atoms_expression(g,sc,&atoms,Qualification::Desired,pin)?);}}
   contents.push(expr(g,sc,Expression::Goal{desired,conditions:vec![],constraints},Qualification::Desired,pin)?);}},
  "conversation-sequence"=>{for row in s.answers["clauses"].as_array().into_iter().flatten(){if row["answered"]!=true{continue;}let child=&row["meaning"];let child_act=child["act"].as_str().unwrap_or("");let mode=if child_act=="communication-preference"&&child["actualPreferenceLifetime"]=="historical-or-prospective-source-preference"{ScopeMode::Reported}else if matches!(child_act,"goal"|"goal-deliberation"|"communication-preference"|"source-conditional-goal-assessment"){ScopeMode::Desired}else if matches!(child_act,"source-modal-conversation"|"owner-reported-state"){ScopeMode::Reported}else if child_act=="source-composed-conditional-declaration"{ScopeMode::SourceAttributed}else{sc.mode.clone()};let binder=digest("control.meaning.sequence-clause-binding",&json!([sc.binding_scope,row["sourceSpan"]]))?;let child_scope=scope(s,mode,&s.source,&binder,&s.language,decode(&row["answerTime"],"source clause answer time").unwrap_or(s.time))?;
    let child_pin=if let Some((a,b))=row["sourceSpan"][0].as_u64().zip(row["sourceSpan"][1].as_u64()){if s.text.get(a as usize..b as usize)==row["originalText"].as_str(){g.add_source(owner_pin(s,Some([s.source_text_origin_offset.saturating_add(a),s.source_text_origin_offset.saturating_add(b)])))?}else{continue;}}else{pin.into()};contents.extend(meaning_roots(s,g,child,&child_scope,&child_pin,depth+1)?);}},
  _=>{if let Some(atoms)=actual_atoms(&m["atoms"]){contents.push(atoms_expression(g,sc,&atoms,q.clone(),pin)?);}},
 }
 if contents.is_empty(){if let Some(id)=source_contract(g,sc,&m["sourceObligationContract"],pin)?{contents.push(id);}else if act.is_empty(){return Ok(vec![]);}else{contents.push(unresolved(g,sc,m,pin,"original meaning route has no independently admitted canonical proposition")?);}}
 let mut out=vec![];for mut content in contents{
  let f=force(act,m);if matches!(f,SpeechForce::Question|SpeechForce::Count|SpeechForce::Alternative|SpeechForce::Explain){
   let descriptors=m["sourceTypedAnswerConstraints"].as_array().cloned().unwrap_or_else(||if m["sourceTypedAnswerConstraint"].is_object(){vec![m["sourceTypedAnswerConstraint"].clone()]}else{vec![]});let mut constraints=vec![];
   for descriptor in descriptors{let Some(label)=descriptor["classDescriptor"].as_str().filter(|v|!v.is_empty())else{continue;};let name=descriptor["answerVariable"].as_str().unwrap_or("answer");let variable=g.add_term(sc,TermKind::Variable{name:name.into(),binder:sc.binding_scope.clone().unwrap_or_else(||sc.identity.clone())})?;let class=g.add_term(sc,TermKind::Concept{namespace:format!("{}:source-class",sc.language.as_deref().unwrap_or("unknown")),identity:label.into()})?;constraints.push(TypeConstraint{variable_term:variable,class_term:class,original_descriptor:descriptor.clone(),original_role_position:descriptor["answerRolePosition"].as_u64()});}
   let excluded=m.get("excludedBinding").filter(|v|!v.is_null()).cloned();if !constraints.is_empty()||excluded.is_some(){content=expr(g,sc,Expression::QueryScope{content,class_constraints:constraints,excluded_binding:excluded},q.clone(),pin)?;}
  }
  let native_topic_pins=if act=="topic-summary"&&m["actualNativeTopicInquiry"].is_object(){g.expressions.get(&content).map(|r|r.source_pins.clone())}else{None};let speech=expr(g,sc,Expression::Speech{force:f,content,original_act:act.into()},q.clone(),pin)?;if let Some(pins)=native_topic_pins{g.require_source_dependencies(&speech,&pins)?;}out.push(speech);
 }
 Ok(out)
}
fn meaning_mode(m:&Value)->ScopeMode{match m["act"].as_str(){Some("communication-preference") if m["actualPreferenceLifetime"]=="historical-or-prospective-source-preference"=>ScopeMode::Reported,Some("goal"|"goal-deliberation"|"source-deferred-computational-objective"|"communication-preference"|"source-conditional-goal-assessment")=>ScopeMode::Desired,Some("source-modal-conversation"|"owner-reported-state")=>ScopeMode::Reported,Some("source-grounded-document-explanation"|"source-context-review"|"source-owner-lexical-definition"|"source-composed-conditional-declaration")=>ScopeMode::SourceAttributed,_=>ScopeMode::NativeContext}}
fn original_acquired_concept_profiles(s:&Interaction)->Option<&Value>{
 let valid=|c:&Value|c["originalObjective"]==s.text&&c["originalSha256"]==hash(&s.text)&&c["externalEffectsAuthorized"]==false;
 let analyzed=&s.objective_analysis["sourceObligationContract"];
 let rows=&analyzed["actualOriginalScopedConceptualRoleProfiles"];
 if valid(analyzed)&&rows.as_array().is_some_and(|v|!v.is_empty()){return Some(rows);}
 let contract=super::source_requested_operation::cached_current_contract(s).filter(|c|valid(c))?;
 let rows=&contract["actualOriginalScopedConceptualRoleProfiles"];
 rows.as_array().is_some_and(|v|!v.is_empty()).then_some(rows)
}
fn meaning_digest(s:&Interaction)->Result<String,String>{
 let priors=s.evidence.current_qualified_native_role_priors(&s.text)?;
 let concepts=original_acquired_concept_profiles(s);
 let base=if let Some(concepts)=concepts{
    let source_concept_pin=digest("control.meaning.actual-acquired-original-concept-domains",concepts)?;
    digest("control.meaning.actual-native-input-with-source-concept-domains",&json!([s.meaning,priors,source_concept_pin]))
 }else if priors.is_empty(){digest("control.meaning.actual-native-input",&s.meaning)}
 else{digest("control.meaning.actual-native-input-with-reviewed-role-evidence",&json!([s.meaning,priors]))}?;
 let partial=dialogue::current_conditional_goal_records(s).into_iter().filter(|r|r["conditionalGoalReading"]["actualOriginalGoalRelationScopeUnresolved"]==true).filter_map(|r|r["digest"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();if !partial.is_empty(){digest("control.meaning.current-input-with-original-partial-goal-relationship",&json!([base,partial]))}else{Ok(base)}
}
/// The same acquired interlingual lexical domains that shape the
/// executive's generalization profile now enter the canonical meaning
/// graph. Source roles and lexical concepts are competing interpretations,
/// not entities, asserted world facts, or automatically selected senses.
fn add_acquired_source_concept_domains(s:&Interaction,g:&mut MeaningGraph,roots:&[String],owner:&str)->Result<(),String>{
 let Some(rows)=original_acquired_concept_profiles(s)else{return Ok(());};
 let mut seen=BTreeSet::<String>::new();
 let add=(||->Result<(),String>{
 for frame in rows.as_array().into_iter().flatten(){
   if frame["externalEffectsAuthorized"]!=false||frame["actualRoleOrEntityIdentityNotEstablished"]!=true{continue;}
   let Some(language)=frame["actualAcquiredSourceLanguage"].as_str()else{continue;};
   let Some(revision)=frame["actualSourceStructureRevision"].as_str()else{continue;};
   for domain in std::iter::once(&frame["actualOriginalPredicateConceptDomain"]).chain(frame["actualOriginalArgumentConceptDomains"].as_array().into_iter().flatten()){
      if domain["actualOriginalConceptNotSelected"]!=true{continue;}
      let Ok([a,b])=decode::<[u64;2]>(&domain["originalSpan"],"original acquired lexical source role span")else{continue;};
      let Some(raw)=s.text.get(a as usize..b as usize).filter(|v|a<b&&domain["originalSurface"]==*v)else{continue;};
      let Some(role)=domain["sourceRole"].as_str().filter(|v|!v.is_empty())else{continue;};
      let (Some(a),Some(b))=(a.checked_add(s.source_text_origin_offset),b.checked_add(s.source_text_origin_offset))else{continue;};
      for witness in domain["actualOriginalLexicalConceptEvidence"].as_array().into_iter().flatten(){
        if witness["actualConceptNotSelected"]!=true{continue;}
        let Some(identity)=witness["actualOriginalConceptIdentity"].as_str().filter(|v|!v.is_empty())else{continue;};
        let Some(form)=witness["actualOriginalConceptDomainKind"].as_str()else{continue;};
        let source_root=&witness["actualOriginalLexicalSourceSha256s"];
        let Some(hashes)=source_root.as_array().filter(|v|!v.is_empty()&&v.iter().all(|r|r.as_str().is_some_and(|x|x.len()==64&&x.bytes().all(|b|b.is_ascii_hexdigit()))))else{continue;};
        let key=digest("control.meaning.original-concept-occurrence-domain",&json!([s.source,frame["actualOriginalPredicateSpan"],[a,b],role,raw,form,identity,hashes]))?;
        if !seen.insert(key.clone()){continue;}
        let sc=scope(s,ScopeMode::Unresolved,&s.source,&key,language,s.time)?;
        let mut pins=BTreeSet::from([owner.to_owned()]);
        for original in hashes.iter().filter_map(Value::as_str){
           pins.insert(g.add_source(SourcePin{root:format!("native-original-lexical-source:{original}"),modality:Modality::LearnedSource,
              sha256:Some(original.into()),sha256_kind:Some("original-lexical-source-file".into()),scope_digest:Some(key.clone()),
              original_byte_span:None,original_time_interval_us:None,model_revision:Some(revision.into()),receipt_digest:Some(key.clone())})?);
        }
        let literal=g.add_term(&sc,TermKind::Literal{value:json!(raw)})?;
        let source_role=g.add_term(&sc,TermKind::Literal{value:json!(role)})?;
        let concept=g.add_term(&sc,TermKind::Concept{namespace:"source-original-lexical-interlingual-candidate".into(),identity:identity.into()})?;
        let reading=g.add_expression(&sc,Expression::SourceRole{predicate:"acquired-original-lexical-role-concept-candidate".into(),
          roles:vec![SourceRole{role:"exact-source-form".into(),term:literal,original_span:Some([a,b]),span_coordinate:"original-owner-utterance-byte".into()},
           SourceRole{role:"acquired-original-grammatical-role".into(),term:source_role,original_span:Some([a,b]),span_coordinate:"original-owner-utterance-byte".into()},
           SourceRole{role:form.into(),term:concept,original_span:None,span_coordinate:"original-lexical-source-concept".into()}],
          original_scope_digest:key},Qualification::CompetingInterpretation,pins.clone())?;
        for root in roots{g.link(root,&reading,ContextLinkKind::SupportingEvidence,pins.clone())?;}
      }
   }
 }
 Ok(())
 })();
 match add{Ok(())=>Ok(()),Err(e)if e.starts_with("E_RESOURCE")=>Ok(()),Err(e)=>Err(e)}
}
fn original_span(s:&Interaction)->Option<[u64;2]>{(!s.text.is_empty()).then_some([s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)])}
fn add_role_transfers(s:&Interaction,g:&mut MeaningGraph,roots:&[String],owner:&str)->Result<(),String>{
 for mapping in s.meaning["roleEquivalenceTransfer"].as_array().into_iter().flatten(){
  if mapping["sourceDisjointValidated"]!=true||mapping["worldFactsAsserted"]!=false{continue;}
  let(Ok(original),Ok(projected))=(decode::<Atom>(&mapping["originalAtom"],"actual original role mapping"),decode::<Atom>(&mapping["transformedAtom"],"actual projected role mapping"))else{continue;};
  let mut sources=mapping["fitSources"].as_array().into_iter().flatten().chain(mapping["heldoutSources"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  for branch in mapping["actualOriginalSourceSenseBranchProofs"].as_array().into_iter().flatten(){for edge in branch["actualExactSourceRoleMappingPath"].as_array().into_iter().flatten(){sources.extend(edge["fitSources"].as_array().into_iter().flatten().chain(edge["heldoutSources"].as_array().into_iter().flatten()).chain(edge["actualOriginalLexicalOriginSources"].as_array().into_iter().flatten()).chain(edge["actualOriginalContextSenseSources"].as_array().into_iter().flatten()).filter_map(Value::as_str).filter(|v|registered_utterance(v)).map(str::to_owned));}}
  for edge in mapping["mappingPath"].as_array().into_iter().flatten(){sources.extend(edge["fitSources"].as_array().into_iter().flatten().chain(edge["heldoutSources"].as_array().into_iter().flatten()).chain(edge["actualOriginalContextSenseSources"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned));}
  if sources.len()<3||sources.iter().any(|v|!registered_utterance(v)){continue;}
  let digest=digest("control.meaning.independently-qualified-role-transfer",mapping)?;let mut pins=BTreeSet::from([owner.into()]);
  for source in sources{pins.insert(g.add_source(SourcePin{root:source,modality:Modality::LearnedSource,sha256:None,sha256_kind:None,scope_digest:None,original_byte_span:None,original_time_interval_us:None,model_revision:s.model["revision"].as_str().map(str::to_owned),receipt_digest:Some(digest.clone())})?);}
  let sc=scope(s,ScopeMode::SourceAttributed,&s.source,&digest,&s.language,s.time)?;
  let old=g.add_atom(&sc,&original,owner,Qualification::SourceAttributed)?;let new=g.add_atom(&sc,&projected,owner,Qualification::SourceAttributed)?;
  let e=g.add_expression(&sc,Expression::RoleEquivalence{original:old,projected:new,original_mapping_digest:digest.clone(),source_disjoint_qualified:true},Qualification::SourceAttributed,pins.clone())?;
  for root in roots{if g.exact_atoms(root).is_some_and(|atoms|atoms.contains(&projected)){g.require_source_dependencies(root,&pins)?;g.link(root,&e,ContextLinkKind::SourceDependency,pins.clone())?;}}
 }
 Ok(())
}
/// Ellipsis obtains its unstated native predicate and unchanged roles
/// from the exact earlier inquiry. The earlier query itself is not revised
/// or re-executed as authority; only the new independent read-only meaning
/// is admitted, with every inherited source dependency retained.
fn add_pragmatic_query_continuation(s:&Interaction,g:&mut MeaningGraph,roots:&[String],owner:&str)->Result<(),String>{
 let row=&s.meaning["actualPragmaticQuestionContinuation"];if row.is_null(){return Ok(());}
 if row["actualOriginalInquiryNotSuperseded"]!=true||row["actualPriorInquiryIntentRevised"]!=false||row["actualAllUnchangedOriginalArgumentRolesPreserved"]!=true||row["worldFactsAsserted"]!=false||row["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: native continuation source qualification".into());}
 let id=row["priorQueryIdentity"].as_str().ok_or("E_SCOPE: original continuation inquiry identity")?;
 let prior=dialogue::prior_inquiry_for_continuation(s,id).ok_or("E_SCOPE: original continuation inquiry source withdrawn")?;
 if prior["originalSource"]!=row["priorQuestionSource"]||prior["query"]!=row["priorOriginalNativeQuery"]||prior["originalText"]!=row["priorOriginalQuestionText"]||prior["meaningRoots"]!=row["priorOriginalMeaningRoots"]||!prior["queryIntentSupersededBy"].is_null(){return Err("E_INTEGRITY: inherited original inquiry scope changed".into());}
 let previous=actual_atoms(&prior["query"]["atoms"]).ok_or("E_SCOPE: original continuation query atoms")?;let current=actual_atoms(&s.meaning["atoms"]).ok_or("E_SCOPE: actual continued query atoms")?;
 if previous.len()!=current.len()||row["actualContinuedNativeQuery"]["atoms"]!=json!(current)||row["actualContinuedNativeQuery"]["act"]!=s.meaning["act"]||prior["query"]["act"]!=s.meaning["act"]||prior["query"]["excludedBinding"]!=s.meaning["excludedBinding"]{return Err("E_INTEGRITY: current continuation changed original query projection".into());}
 let changes=decode::<Vec<(usize,usize)>>(&row["actualChangedArgumentOccurrences"],"exact continuation changed role occurrences")?;let changed=changes.iter().copied().collect::<BTreeSet<_>>();if changed.is_empty()||changed.len()!=changes.len(){return Err("E_INTEGRITY: duplicate or empty continuation role scope".into());}
 for (i,(a,b)) in previous.iter().zip(&current).enumerate(){if a.predicate!=b.predicate||a.negative!=b.negative||a.arguments.len()!=b.arguments.len(){return Err("E_INTEGRITY: inherited continuation predicate or polarity changed".into());}
  for(j,(x,y))in a.arguments.iter().zip(&b.arguments).enumerate(){if !changed.contains(&(i,j))&&x!=y{return Err("E_INTEGRITY: inherited continuation altered unrelated argument".into());}}
 }
 if changed.iter().any(|(i,j)|previous.get(*i).and_then(|a|a.arguments.get(*j)).is_none()){return Err("E_INTEGRITY: continuation role occurrence outside exact original query".into());}
 if let Some(var)=row["actualSharedVariableBindingPreserved"].as_str(){
  let value=changed.iter().find_map(|&(i,j)|if previous[i].arguments[j]["var"].as_str()==Some(var){Some(current[i].arguments[j].clone())}else{None}).ok_or("E_INTEGRITY: original continued answer role binding absent")?;let mut binding=Bindings::new();binding.insert(var.into(),value);
  let rebuilt=previous.iter().map(|a|semantic::substitute_atom(a,&binding)).collect::<Result<Vec<_>,_>>()?;if rebuilt!=current{return Err("E_INTEGRITY: continuation broke shared original answer variable identity".into());}
 }else{let(first_i,first_j)=changes[0];let old=&previous[first_i].arguments[first_j];let new=&current[first_i].arguments[first_j];if !semantic::variables(old).is_empty()||changed.iter().any(|&(i,j)|previous[i].arguments[j]!=*old||current[i].arguments[j]!=*new){return Err("E_INTEGRITY: continuation changed unrelated original participant identity".into());}}
 let [root]=roots else{return Err("E_INTEGRITY: continued query did not retain one independently admitted native meaning".into());};if g.exact_native_query(root).is_none_or(|(_,atoms)|atoms!=current){return Err("E_INTEGRITY: continued graph query differs from source-role projection".into());}
 let prior_source=prior["originalSource"].as_str().filter(|v|registered_utterance(v)).ok_or("E_SCOPE: continued prior owner source")?;let prior_text=prior["originalText"].as_str().ok_or("E_SCOPE: original inquiry source text")?;let prior_sha=hash(prior_text);if row["priorOriginalQuestionSha256"]!=prior_sha{return Err("E_INTEGRITY: inherited original question bytes changed".into());}
 let original_span=decode::<[u64;2]>(&row["priorOriginalQuestionSpan"],"original prior inquiry source span").ok().filter(|[a,b]|a<b&&b-a==prior_text.len()as u64);
 let prior_pin=g.add_source(SourcePin{root:prior_source.into(),modality:Modality::OwnerUtterance,sha256:Some(prior_sha),sha256_kind:Some(if original_span.is_some(){"original-utterance-span-bytes".into()}else{"original-utterance-bytes".into()}),scope_digest:None,original_byte_span:original_span,original_time_interval_us:None,model_revision:None,receipt_digest:None})?;
 let source=row["actualOriginalOwnerContinuationSource"].as_str().filter(|v|registered_utterance(v)).ok_or("E_SCOPE: source continuation original fragment utterance")?;let fragment_text=row["actualOriginalOwnerContinuationText"].as_str().ok_or("E_SCOPE: source continuation original bytes")?;let fragment_sha=hash(fragment_text);
 if row["actualOriginalOwnerContinuationSha256"]!=fragment_sha{return Err("E_INTEGRITY: continued original fragment source bytes changed".into());}let fragment=&row["actualOriginalContinuationFragment"];let Some([a,b])=decode::<[u64;2]>(&fragment["actualOriginalFragmentSpan"],"exact source continuation operand span").ok()else{return Err("E_SCOPE: original continuation operand span".into());};
 if fragment_text.get(a as usize..b as usize)!=fragment["actualOriginalFragmentText"].as_str(){return Err("E_INTEGRITY: original continuation operand text changed".into());}
 let offset=row["actualOriginalOwnerContinuationSourceOffset"].as_u64().ok_or("E_SCOPE: original continuation source offset")?;let fragment_pin=g.add_source(SourcePin{root:source.into(),modality:Modality::OwnerUtterance,sha256:Some(fragment_sha),sha256_kind:Some("original-utterance-span-bytes".into()),scope_digest:None,original_byte_span:Some([offset,offset.saturating_add(fragment_text.len()as u64)]),original_time_interval_us:None,model_revision:fragment["actualOriginalStructureRevision"].as_str().map(str::to_owned),receipt_digest:None})?;
 let mut pins=BTreeSet::from([owner.into(),prior_pin.clone(),fragment_pin]);for source in prior["meaningRoots"].as_array().into_iter().flatten().chain(row["sourceRoots"].as_array().into_iter().flatten()).filter_map(Value::as_str).filter(|v|registered_utterance(v)){
  if pins.iter().any(|id|g.sources.get(id).is_some_and(|p|p.root==source)){continue;}let originals=g.sources.iter().filter(|(_,p)|p.root==source).map(|(id,_)|id.clone()).collect::<Vec<_>>();if originals.is_empty(){pins.insert(g.add_source(SourcePin{root:source.into(),modality:Modality::LearnedSource,sha256:None,sha256_kind:None,scope_digest:None,original_byte_span:None,original_time_interval_us:None,model_revision:None,receipt_digest:row["priorQuestionDigest"].as_str().map(str::to_owned)})?);}else{pins.extend(originals);}
 }
 let old=g.alternatives.iter().filter(|a|g.sources.get(&a.original_source_pin).is_some_and(|p|p.root==prior_source&&p.sha256.as_deref()==prior["actualOriginalQuestionSha256"].as_str().or(row["priorOriginalQuestionSha256"].as_str()))).find(|a|g.exact_native_query(&a.expression).is_some_and(|(_,v)|v==previous)).map(|a|a.expression.clone());
 let old=if let Some(old)=old{old}else{let binder=digest("control.meaning.inherited-original-query-scope",&prior["query"])?;let sc=scope(s,ScopeMode::SourceAttributed,prior_source,&binder,prior["originalLanguage"].as_str().unwrap_or(&s.language),decode(&prior["originalTime"],"source original question time")?)?;
  let content=atoms_expression(g,&sc,&previous,Qualification::SourceAttributed,&prior_pin)?;let f=if prior["query"]["act"]=="count-query"{SpeechForce::Count}else{SpeechForce::Question};expr(g,&sc,Expression::Speech{force:f,content,original_act:prior["query"]["act"].as_str().unwrap_or("query").into()},Qualification::SourceAttributed,&prior_pin)?};
 g.require_source_dependencies(root,&pins)?;g.link(root,&old,ContextLinkKind::SourceDependency,pins)?;Ok(())
}
/// A native typed inquiry replay is a current read-only selection of an
/// earlier original semantic object. Its query/class role bytes still
/// belong to that earlier owner source, not to the current selector words.
fn build_retained_typed_inquiry(s:&Interaction)->Result<Option<(MeaningGraph,Vec<String>)>,String>{
 let replay=&s.meaning["actualTypedInquiryReplay"];if !replay.is_object(){return Ok(None);}if replay["actualOriginalTypedScopePreserved"]!=true||replay["priorAnswerNotCurrentProof"]!=true||replay["externalEffectsAuthorized"]!=false||replay["actualCurrentSelectorSource"]!=s.source||replay["actualOriginalTime"]!=json!(s.time){return Err("E_INTEGRITY: retained typed inquiry selection changed".into());}
 let id=replay["actualRetainedInquiryIdentity"].as_str().ok_or("E_SCOPE: retained typed inquiry identity")?;let prior=dialogue::prior_inquiry_for_continuation(s,id).ok_or("E_SCOPE: prior typed inquiry withdrawn")?;let query=&prior["query"];
 let original_scope=digest("control.source-typed-retained-query-scope",&json!([prior["queryIdentity"],prior["originalSource"],prior["actualOriginalQuestionSha256"],prior["actualAbsoluteOriginalSourceSpan"],query,prior["meaningRoots"],prior["originalTime"]]))?;
 if replay["actualOriginalTypedInquiryScopeDigest"]!=original_scope||prior["originalSource"]!=replay["actualOriginalSource"]||prior["actualOriginalQuestionSha256"]!=replay["actualOriginalTextSha256"]||prior["actualAbsoluteOriginalSourceSpan"]!=replay["actualOriginalSourceSpan"]||prior["meaningRoots"]!=replay["actualOriginalMeaningRoots"]||query["exactTypedNativeQueryScopeVerified"]!=true||query["actualOriginalTypedMeaningAlternatives"]!=s.meaning["actualIndependentTypedMeaningAlternatives"]||!prior["queryIntentSupersededBy"].is_null(){return Err("E_INTEGRITY: original typed inquiry scope no longer matches".into());}
 let source=prior["originalSource"].as_str().filter(|v|registered_utterance(v)).ok_or("E_SCOPE: original typed query source")?;let raw=prior["originalText"].as_str().ok_or("E_SCOPE: original typed query text")?;let span=decode::<[u64;2]>(&prior["actualAbsoluteOriginalSourceSpan"],"original typed inquiry byte scope")?;if hash(raw)!=replay["actualOriginalTextSha256"].as_str().unwrap_or("")||span[1].saturating_sub(span[0])!=raw.len()as u64{return Err("E_INTEGRITY: original typed inquiry bytes".into());}
 let language=prior["originalLanguage"].as_str().ok_or("E_SCOPE: original typed language")?;let mut graph=graph_for(s)?;let selector=graph.add_source(owner_pin(s,original_span(s)))?;let original=graph.add_source(SourcePin{root:source.into(),modality:Modality::OwnerUtterance,sha256:Some(hash(raw)),sha256_kind:Some("original-utterance-bytes".into()),scope_digest:Some(original_scope.clone()),original_byte_span:Some(span),original_time_interval_us:None,model_revision:None,receipt_digest:Some(original_scope.clone())})?;
 let mut pins=BTreeSet::from([selector.clone(),original.clone()]);for root in prior["meaningRoots"].as_array().into_iter().flatten().filter_map(Value::as_str){if root==source||root==s.source{continue;}pins.insert(graph.add_source(SourcePin{root:root.into(),modality:Modality::LearnedSource,sha256:None,sha256_kind:None,scope_digest:Some(original_scope.clone()),original_byte_span:None,original_time_interval_us:None,model_revision:None,receipt_digest:Some(original_scope.clone())})?);}
 let readings=query["actualOriginalTypedMeaningAlternatives"].as_array().ok_or("E_SCOPE: original typed query alternatives")?;let mut roots=vec![];for m in readings{let identity=digest("control.meaning.retained-native-typed-query-reading",&json!([original_scope,m]))?;let sc=scope(s,ScopeMode::NativeContext,source,&identity,language,s.time)?;for root in meaning_roots(s,&mut graph,m,&sc,&original,0)?{graph.require_source_dependencies(&root,&pins)?;graph.admit_alternative(root.clone(),original.clone(),identity.clone(),if readings.len()==1{Admission::IndependentlyAdmitted}else{Admission::CompetingCompleteReading},semantic_position(s),Some(span))?;roots.push(root);}}
 if roots.is_empty(){return Err("E_SCOPE: original typed query has no canonical roots".into());}graph.validate()?;Ok(Some((graph,roots)))
}
/// Keep independently qualified numerical role observations in the common
/// graph, with exact current source span and original Work revision. These
/// are alternative structural observations, not admitted world facts or a
/// mutation of native role assignments. Only exact agreement with a selected
/// independently acquired current grammar reading supplies a supporting link.
fn add_current_role_priors(s:&Interaction,graph:&mut MeaningGraph,roots:&[String],owner:&str)->Result<(),String>{
 let rows=s.evidence.current_qualified_native_role_priors(&s.text)?;
 let chosen=&s.meaning["actualNativeRoleConditionedGrammarProposal"];let chosen_partial=matches!(chosen["actualNumericalInferenceRoleFactorBranch"].as_str(),Some("part-of-speech"|"dependency-relation"|"composed-role-factors"));let composed_factors=chosen["actualNumericalInferenceRoleFactorBranch"]=="composed-role-factors";
 let combined=chosen["actualContributingRoleSources"].as_array().filter(|v|!v.is_empty());
 // A composed learned reading is not itself a qualified model. Reopen
 // every independently qualified member and the exact role constraints it
 // supplied before allowing the proposed integrated meaning to survive.
 let mut combined_roots=BTreeSet::<String>::new();
 let mut expected_combined_factors=BTreeSet::<String>::new();
 // Derive the exact independent factor scope from the original role label.
 // A POS+relation conjunction is not itself a qualified full joint label.
 let factor_scope=|label:&Value|->Option<&'static str>{
  let mut parts=label.as_str()?.split(':');if parts.next()!=Some("ud"){return None;}let pos=parts.next()?;let role=parts.next()?;if parts.next().is_some()||pos.is_empty()||role.is_empty(){return None;}
  match(pos,role){("*","*")=>None,("*",_)=>Some("dependency-relation"),(_,"*")=>Some("part-of-speech"),_=>Some("joint")}
 };
 if let Some(bindings)=combined{
  if (!composed_factors&&bindings.len()<2)||chosen["actualOriginalFullSourceSha256"]!=hash(&s.text)||chosen["actualOriginalNativeGrammarScoresUnmodified"]!=true||chosen["actualRoleTruthEstablished"]!=false||composed_factors&&chosen["actualComposedJointRoleIndependentlyQualified"]!=false{return Err("E_INTEGRITY: combined learned role proposal scope".into());}
  let mut expected=BTreeSet::<String>::new();let mut checkpoints=BTreeSet::<String>::new();let mut component_scopes=BTreeSet::<String>::new();let mut compatible=BTreeMap::<[u64;2],(Option<String>,Option<String>)>::new();
  for binding in bindings{
   let root=binding["sourceRoot"].as_str().ok_or("E_INTEGRITY: combined role source")?;
   let checkpoint=binding["exactCheckpointSha256"].as_str().ok_or("E_INTEGRITY: combined role checkpoint")?;
   if !combined_roots.insert(root.into())||!checkpoints.insert(checkpoint.into()){return Err("E_INTEGRITY: duplicate combined role model or source".into());}
   let live=rows.iter().find(|r|r["sourceRoot"]==root&&r["sourceRevision"]==binding["sourceRevision"]&&r["sourceSha256"]==binding["sourceSha256"]&&r["actualCurrentQualifiedNativeRoleProjection"]["exactCheckpointSha256"]==checkpoint).ok_or("E_SCOPE: combined role source withdrawn or revision changed")?;
   let prior=&live["actualCurrentQualifiedNativeRoleProjection"];
   if chosen["actualNumericalInferenceContextBranch"]=="exact-context-conditioned"&&!prior["actualOriginalNumericalContextBranches"].as_array().into_iter().flatten().any(|r|r["branch"]==chosen["actualNumericalInferenceContextBranch"]&&r["actualInferencePrefixSha256"]==chosen["actualNumericalInferencePrefixSha256"]&&r["actualOriginalContextSourcePins"]==chosen["actualOriginalContextSourcePins"]&&r["complete"]==true){return Err("E_SCOPE: combined role context source changed".into());}
   let constraints=binding["actualContributedRoleConstraints"].as_array().filter(|v|!v.is_empty()).ok_or("E_INTEGRITY: empty combined role member")?;
   for constraint in constraints{
    let span=&constraint["exactOriginalFullSourceSpan"];let label=&constraint["actualIndependentLearnedRole"];
    let role_scope=factor_scope(label).ok_or("E_INTEGRITY: malformed independently learned role factor")?;
    if constraint["actualRoleFactorScope"].as_str().unwrap_or(role_scope)!=role_scope||constraint["actualCompleteJointRoleConstraint"].as_bool().is_some_and(|v|v!=(role_scope=="joint"))||(!composed_factors&&chosen["actualNumericalInferenceRoleFactorBranch"]!=role_scope){return Err("E_INTEGRITY: independently qualified role factor scope changed".into());}
    if !prior["actualQualifiedNativeRolePriors"].as_array().into_iter().flatten().any(|r|r["originalByteSpan"]==*span&&r["actualPredictedOriginalStructuralRole"]==*label&&r["actualRoleFactorScope"].as_str().unwrap_or("joint")==role_scope&&r["actualInferenceContextBranch"].as_str().unwrap_or("legacy-current-only")==chosen["actualNumericalInferenceContextBranch"].as_str().unwrap_or("")&&r["actualInferencePrefixSha256"].as_str().unwrap_or("")==chosen["actualNumericalInferencePrefixSha256"].as_str().unwrap_or("")){return Err("E_SCOPE: combined role original observation no longer available".into());}
    let current=decode::<[u64;2]>(span,"exact combined role factor span")?;
    let fields=label.as_str().unwrap().split(':').collect::<Vec<_>>();
    let pair=compatible.entry(current).or_default();
    for(target,value)in [(&mut pair.0,fields[1]),(&mut pair.1,fields[2])]{if value=="*"{continue;}if target.as_deref().is_some_and(|known|known!=value){return Err("E_INTEGRITY: incompatible independently learned role factors conjoined".into());}*target=Some(value.into());}
    component_scopes.insert(role_scope.into());
    expected.insert(json!([span,label,role_scope]).to_string());
    expected_combined_factors.insert(json!([root,span,label,role_scope]).to_string());
   }
  }
  if composed_factors&&(component_scopes.len()<2||chosen["actualIndependentComponentScopes"]!=json!(component_scopes)){return Err("E_INTEGRITY: independent component conjunction scope changed".into());}
  let projected=chosen["actualRoleConstraintWitnesses"].as_array().into_iter().flatten().filter_map(|w|{
   let role_scope=factor_scope(&w["actualIndependentLearnedRole"])?;
   if w["actualRoleFactorScope"].as_str().unwrap_or(role_scope)!=role_scope||w["actualCompleteJointRoleConstraint"].as_bool().is_some_and(|v|v!=(role_scope=="joint")){return None;}
   Some(json!([w["exactOriginalFullSourceSpan"],w["actualIndependentLearnedRole"],role_scope]).to_string())
  }).collect::<BTreeSet<_>>();
  if expected!=projected{return Err("E_INTEGRITY: combined role constraint completeness changed".into());}
 }
 if composed_factors&&combined.is_none(){return Err("E_INTEGRITY: missing composed role source bindings".into());}
 if rows.is_empty(){if chosen_partial{return Err("E_SCOPE: selected learned partial-role source unavailable".into());}return Ok(());}let before=graph.clone();let retained_role_context=retained(s)?;let chosen_context=s.meaning["actualNativeRoleConditionedGrammarProposal"]["actualNumericalInferenceContextBranch"]=="exact-context-conditioned";let mut selected_context_bound=false;let mut selected_factor_bound=false;let mut combined_pins=BTreeSet::new();let mut reopened_combined=BTreeSet::<String>::new();let mut reopened_combined_factors=BTreeSet::<String>::new();let result=(||->Result<(),String>{
  for source in rows{let prior=&source["actualCurrentQualifiedNativeRoleProjection"];let Some(language)=prior["sourceLanguage"].as_str()else{continue;};let Some(root)=source["sourceRoot"].as_str()else{continue;};let receipt=digest("control.meaning.current-independent-source-role-projection",prior)?;let work_pin=graph.add_source(SourcePin{root:root.into(),modality:Modality::StructuredWork,sha256:source["sourceSha256"].as_str().map(str::to_owned),sha256_kind:Some("reviewed-current-source-role-projection".into()),scope_digest:source["sourceRevision"].as_str().map(str::to_owned),original_byte_span:None,original_time_interval_us:None,model_revision:prior["exactCheckpointSha256"].as_str().map(str::to_owned),receipt_digest:Some(receipt.clone())})?;
   let sc=scope(s,ScopeMode::Unresolved,&s.source,&receipt,language,s.time)?;let selected_combined=combined_roots.contains(root);if selected_combined{combined_pins.insert(work_pin.clone());reopened_combined.insert(root.into());}let base_pins=BTreeSet::from([owner.into(),work_pin]);for row in prior["actualQualifiedNativeRolePriors"].as_array().into_iter().flatten(){let Some([a,b])=decode::<[u64;2]>(&row["originalByteSpan"],"exact current role span").ok()else{continue;};let Some(label)=row["actualPredictedOriginalStructuralRole"].as_str()else{continue;};let surface=row["originalSurface"].as_str().unwrap_or("");let branch=row["actualInferenceContextBranch"].as_str().unwrap_or("legacy-current-only");if branch=="caller-supplied-context"{continue;}let mut pins=base_pins.clone();let mut original_context_pins=BTreeSet::new();
    if branch=="exact-context-conditioned"{
     let allowed=prior["actualOriginalNumericalContextBranches"].as_array().into_iter().flatten().find(|v|v["branch"]==branch&&v["actualInferencePrefixSha256"]==row["actualInferencePrefixSha256"]&&v["complete"]==true).and_then(|r|r["actualOriginalContextSourcePins"].as_array()).filter(|v|!v.is_empty());let Some(allowed)=allowed else{continue;};
     let mut complete=true;
     for context in allowed{let Some(pin)=context["actualCanonicalSourcePinIdentity"].as_str().and_then(|id|retained_role_context.as_ref().and_then(|g|g.sources.get(id)))else{complete=false;break;};
      let span=decode::<[u64;2]>(&context["originalSourceSpan"],"exact numerical context source span").ok();if pin.modality!=Modality::OwnerUtterance||Some(pin.root.as_str())!=context["sourceRoot"].as_str()||pin.original_byte_span!=span||pin.sha256.as_deref()!=context["originalTextSha256"].as_str(){complete=false;break;}
      original_context_pins.insert(graph.add_source(pin.clone())?);
     }
     if !complete{if chosen_context&&s.meaning["actualNativeRoleConditionedGrammarProposal"]["actualNumericalInferencePrefixSha256"]==row["actualInferencePrefixSha256"]{return Err("E_SCOPE: selected numerical meaning source context withdrawn".into());}continue;}
     pins.extend(original_context_pins.iter().cloned());
    }
    let word=graph.add_term(&sc,TermKind::Literal{value:json!(surface)})?;let role=graph.add_term(&sc,TermKind::Concept{namespace:if row["actualRoleFactorScope"].as_str().is_some_and(|v|v!="joint"){"native-original-annotated-grammatical-role-component".into()}else{"native-original-annotated-grammatical-role".into()},identity:label.into()})?;let original=[a.saturating_add(s.source_text_origin_offset),b.saturating_add(s.source_text_origin_offset)];
    let reading=graph.add_expression(&sc,Expression::SourceRole{predicate:"native-independently-measured-contextual-grammatical-role-hypothesis".into(),roles:vec![SourceRole{role:"actual-current-original-token".into(),term:word,original_span:Some(original),span_coordinate:"original-owner-utterance-byte".into()},SourceRole{role:"conditional-acquired-structural-role".into(),term:role,original_span:None,span_coordinate:"original-source-independent-annotation-role".into()}],original_scope_digest:digest("control.meaning.exact-current-structural-role-witness",row)?},Qualification::CompetingInterpretation,pins.clone())?;
    let agrees=s.objective_analysis["structure"]["tokens"].as_array().into_iter().flatten().any(|token|token["byteSpan"]==json!([a,b])&&token["surface"]==surface&&token["partOfSpeech"].as_str().zip(token["relation"].as_str()).is_some_and(|(pos,rel)|{let relation=rel.split(':').next().unwrap_or(rel);match row["actualRoleFactorScope"].as_str().unwrap_or("joint"){"part-of-speech"=>format!("ud:{pos}:*")==label,"dependency-relation"=>format!("ud:*:{relation}")==label,"joint"=>format!("ud:{pos}:{relation}")==label,_=>false}}));
    let chosen=&s.meaning["actualNativeRoleConditionedGrammarProposal"];let selected_source=if let Some(bindings)=combined{bindings.iter().any(|member|member["sourceRoot"]==root&&member["sourceRevision"]==source["sourceRevision"]&&member["sourceSha256"]==source["sourceSha256"]&&member["actualContributedRoleConstraints"].as_array().into_iter().flatten().any(|r|r["exactOriginalFullSourceSpan"]==json!([a,b])&&r["actualIndependentLearnedRole"]==label))}else{chosen["sourceRoot"]==root&&chosen["sourceRevision"]==source["sourceRevision"]&&chosen["sourceSha256"]==source["sourceSha256"]};let admitted_source_agreement=selected_source&&chosen["actualOriginalFullSourceSha256"]==hash(&s.text)&&(chosen["actualNumericalInferenceContextBranch"].is_null()||chosen["actualNumericalInferenceContextBranch"]==branch&&chosen["actualNumericalInferencePrefixSha256"]==row["actualInferencePrefixSha256"])&&chosen["actualOriginalNativeGrammarScoresUnmodified"]==true&&chosen["actualRoleTruthEstablished"]==false&&chosen["actualRoleConstraintWitnesses"].as_array().into_iter().flatten().any(|w|w["exactOriginalFullSourceSpan"]==json!([a,b])&&w["actualIndependentLearnedRole"]==label&&w["state"]=="independently-agreeing-native-role");
    if selected_combined&&language==s.language&&chosen["actualNumericalInferenceContextBranch"].as_str().unwrap_or("")==branch&&chosen["actualNumericalInferencePrefixSha256"].as_str().unwrap_or("")==row["actualInferencePrefixSha256"].as_str().unwrap_or(""){
     if let Some(role_scope)=factor_scope(&row["actualPredictedOriginalStructuralRole"]){
      let key=json!([root,[a,b],label,role_scope]).to_string();
      if expected_combined_factors.contains(&key){reopened_combined_factors.insert(key);combined_pins.extend(pins.iter().cloned());}
     }
    }
    if (agrees||admitted_source_agreement)&&language==s.language{for root in roots{
     // Selected contextual interpretation requires the original earlier
     // utterances; independently agreeing incumbent grammar merely gets
     // supporting evidence, without retroactive dependence.
     if admitted_source_agreement&&branch=="exact-context-conditioned"{graph.require_source_dependencies(root,&pins)?;selected_context_bound=true;}if admitted_source_agreement&&chosen_partial&&(row["actualRoleFactorScope"]==chosen["actualNumericalInferenceRoleFactorBranch"]||composed_factors&&matches!(row["actualRoleFactorScope"].as_str(),Some("part-of-speech"|"dependency-relation"))){graph.require_source_dependencies(root,&pins)?;selected_factor_bound=true;}
     graph.link(root,&reading,ContextLinkKind::SupportingEvidence,pins.clone())?;
    }}
   }
  }
  if combined.is_some(){if reopened_combined!=combined_roots||reopened_combined_factors!=expected_combined_factors{return Err("E_SCOPE: combined learned role source or independently qualified component dependency unavailable".into());}for root in roots{graph.require_source_dependencies(root,&combined_pins)?;}}
  if chosen_context&&!selected_context_bound{return Err("E_SCOPE: selected numerical contextual role proof was not revalidated".into());}if chosen_partial&&!selected_factor_bound{return Err("E_SCOPE: selected numerical partial-role proof was not revalidated".into());}Ok(())})();match result{Err(e)if e.starts_with("E_RESOURCE")&&!chosen_context&&!chosen_partial&&combined.is_none()=>*graph=before,Err(e)=>return Err(e),Ok(())=>if !serialized_extent(&graph).is_ok_and(|n|n<=graph_budget(s).saturating_sub(8192)){if chosen_context||chosen_partial||combined.is_some(){return Err("E_RESOURCE: selected numerical meaning dependencies exceed graph grant".into());}*graph=before;}}Ok(())
}
fn add_current_original_partial_goal_scope(s:&Interaction,g:&mut MeaningGraph,pin:&str)->Result<Vec<String>,String>{
 let mut out=Vec::new();for row in dialogue::current_conditional_goal_records(s).into_iter().filter(|r|r["conditionalGoalReading"]["actualOriginalGoalRelationScopeUnresolved"]==true){if s.meaning["actualOriginalConditionalGoalRecord"]["digest"]==row["digest"]{continue;}let identity=digest("control.meaning.original-partial-owner-goal-relation",&json!([s.source,row["digest"]]))?;let scoped=scope(s,ScopeMode::Desired,&s.source,&identity,row["originalLanguage"].as_str().unwrap_or(&s.language),s.time)?;
 let m=json!({"act":"source-conditional-goal-assessment","actualOriginalConditionalGoalRecord":row,"actualOriginalGoalRelationScopeUnresolved":true,"externalEffectsAuthorized":false});let roots=meaning_roots(s,g,&m,&scoped,pin,0)?;for root in &roots{g.admit_alternative(root.clone(),pin.to_owned(),identity.clone(),Admission::StructuralAlternative,semantic_position(s),original_span(s))?;}out.extend(roots);}Ok(out)
}
fn build_current(s:&Interaction)->Result<(MeaningGraph,Vec<String>),String>{
 if let Some((mut graph,roots))=build_retained_typed_inquiry(s)?{let pin=graph.add_source(owner_pin(s,original_span(s)))?;let _=add_current_original_partial_goal_scope(s,&mut graph,&pin)?;add_current_role_priors(s,&mut graph,&roots,&pin)?;add_acquired_source_concept_domains(s,&mut graph,&roots,&pin)?;graph.validate()?;return Ok((graph,roots));}
 let mut graph=graph_for(s)?;let pin=graph.add_source(owner_pin(s,original_span(s)))?;
 let input_digest=meaning_digest(s)?;let binder=digest("control.meaning.current-binding",&json!([s.source,s.source_text_origin_offset,input_digest]))?;
 let sc=scope(s,meaning_mode(&s.meaning),&s.source,&binder,&s.language,s.time)?;
 let mut roots=meaning_roots(s,&mut graph,&s.meaning,&sc,&pin,0)?;let mut structural_only=false;
 if roots.is_empty()&&s.objective_analysis["originalObjective"]==s.text&&s.objective_analysis["meaningEstablished"]==false{
  let contract=&s.objective_analysis["sourceObligationContract"];let unknown_scope=scope(s,ScopeMode::Unresolved,&s.source,&binder,&s.language,s.time)?;
  roots=super::meaning_frontier::acquire(s,&mut graph,&unknown_scope,&pin,&s.objective_analysis)?;
  if roots.is_empty(){if let Some(root)=source_contract(&mut graph,&unknown_scope,contract,&pin)?{roots.push(root);}}
  structural_only=!roots.is_empty();
 }
 let admission=if structural_only{Admission::StructuralAlternative}else if roots.len()>1{Admission::CompetingCompleteReading}else{Admission::IndependentlyAdmitted};
 for r in &roots{graph.admit_alternative(r.clone(),pin.clone(),input_digest.clone(),admission.clone(),semantic_position(s),original_span(s))?;}
 let partial_goal_roots=add_current_original_partial_goal_scope(s,&mut graph,&pin)?;if roots.is_empty(){roots=partial_goal_roots;}
 // Explicit selection of an actually displayed acoustic contrast is an
 // ordinary inherited read-only meaning, not a new independent full
 // utterance. Preserve all exact owner, acoustic and display dependencies.
 if s.meaning["actualNativeAcousticCorrection"].is_object(){
  let prior=retained(s)?.ok_or("E_SOURCE: displayed acoustic question no longer retained")?;
  let (_,original_pins)=super::live_ordinary_voice_source::validated_displayed_correction(s,&prior)?.ok_or("E_SCOPE: displayed acoustic correction not validated")?;
  let mut dependencies=original_pins.into_iter().map(|p|graph.add_source(p)).collect::<Result<BTreeSet<_>,_>>()?;
  dependencies.insert(pin.clone());
  for root in &roots{graph.require_source_dependencies(root,&dependencies)?;}
 }

 // Independent parser readings remain distinct alternatives; only actual
 // acquired compositional meanings enter, not scored token hypotheses.
 let mut alternatives=BTreeMap::<String,Value>::new();for row in s.interpretations.as_array().into_iter().flatten(){
  let meaning=&row["meaning"];if !meaning.is_object()||meaning==&s.meaning||meaning["act"].is_null(){continue;}let core=digest("control.meaning.independent-reading",meaning)?;alternatives.entry(core).or_insert_with(||meaning.clone());
 }
 for row in s.meaning["actualIndependentTypedMeaningAlternatives"].as_array().into_iter().flatten(){let core=digest("control.meaning.independent-reading",row)?;if row!=&s.meaning{alternatives.entry(core).or_insert_with(||row.clone());}}
 for (identity,m) in alternatives.into_iter(){let binder=digest("control.meaning.competing-reading-binding",&json!([s.source,identity]))?;let sc=scope(s,meaning_mode(&m),&s.source,&binder,&s.language,s.time)?;let rs=meaning_roots(s,&mut graph,&m,&sc,&pin,0)?;for r in rs{graph.admit_alternative(r,pin.clone(),identity.clone(),Admission::CompetingCompleteReading,semantic_position(s),original_span(s))?;}}
 if let Some(certificate)=s.meaning.get("actualOwnerSelectedOriginalSenseContinuation").filter(|r|r.is_object()){let dependencies=frontier_read_dependencies(s,certificate)?.ok_or("E_SOURCE: original lexical confirmation no longer admitted")?;let mut pins=dependencies.into_iter().map(|p|graph.add_source(p)).collect::<Result<BTreeSet<_>,_>>()?;pins.insert(pin.clone());for root in &roots{graph.require_source_dependencies(root,&pins)?;}}
 add_role_transfers(s,&mut graph,&roots,&pin)?;
 add_pragmatic_query_continuation(s,&mut graph,&roots,&pin)?;
 add_current_role_priors(s,&mut graph,&roots,&pin)?;
 add_acquired_source_concept_domains(s,&mut graph,&roots,&pin)?;
 // A current explicitly reviewed binary receipt contributes only selected
 // original static source relationships. Preserve the accepted language
 // graph when the optional bounded source projection exceeds its extent.
 if s.evidence.has_reviewed_static_artifact(){let before=graph.clone();match super::binary_meaning::ingest(s,&mut graph,&roots,semantic_position(s)){Ok(_)=>{},Err(e)if e.starts_with("E_RESOURCE")=>graph=before.clone(),Err(e)=>return Err(e)}if !serialized_extent(&graph).is_ok_and(|n|n<=graph_budget(s).saturating_sub(8192)){graph=before;}}
 graph.validate()?;Ok((graph,roots))
}
fn validate_current_context_template(s:&Interaction)->Result<(),String>{
 if let Some(certificate)=s.meaning.get("actualOwnerSelectedOriginalSenseContinuation").filter(|r|r.is_object()){if frontier_read_dependencies(s,certificate)?.is_none(){return Err("E_SOURCE: original owner lexical confirmation withdrawn".into());}}
 if s.meaning["actualSourceContextTemplate"]["schema"]=="asterion.control.exact-contextual-meaning-template/1"{let prior=retained(s)?.ok_or("E_SOURCE: inherited contextual meaning graph not retained")?;if dialogue::contextual_template_dependencies(s,&prior)?.is_none(){return Err("E_SOURCE: exact inherited contextual meaning not validated".into());}}if s.meaning["actualNativeAcousticCorrection"].is_object(){let prior=retained(s)?.ok_or("E_SOURCE: original displayed acoustic question not retained")?;if super::live_ordinary_voice_source::validated_displayed_correction(s,&prior)?.is_none(){return Err("E_SOURCE: exact explicit acoustic correction not validated".into());}}Ok(())
}
pub(super) fn admit(s:&mut Interaction)->Result<bool,String>{
 validate_current_context_template(s)?;
 if !contextual_owner_source(s,&s.source)||s.meaning.is_null()&&(s.objective_analysis["originalObjective"]!=s.text||s.objective_analysis["meaningEstablished"]!=false)&&!dialogue::current_conditional_goal_records(s).iter().any(|r|r["conditionalGoalReading"]["actualOriginalGoalRelationScopeUnresolved"]==true){return Ok(false);}
 let identity=meaning_digest(s)?;let current=&s.discourse[CURRENT];
 if valid(current,CURRENT_SCHEMA)&&record_scope_current(s,current)&&current["originalUtteranceSource"]==s.source&&current["originalMeaningDigest"]==identity{return Ok(true);}
 let (graph,roots)=match build_current(s){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{s.discourse["nativeMeaningResourceDeferred"]=json!({"originalSource":s.source,"originalMeaningDigest":identity,"serializedGraphGrant":graph_budget(s),"detail":e,"renewableResourceBudget":true});return Ok(false);},Err(e)=>return Err(e)};
 if roots.is_empty(){return Ok(false);}let record=seal_context(s,json!({"schema":CURRENT_SCHEMA,"originalUtteranceSource":s.source,"originalUtteranceSha256":hash(&s.text),"originalMeaningDigest":identity,"actualPrimaryRoots":roots,"graph":graph,"externalEffectsAuthorized":false}))?;
 if !serialized_extent(&record).is_ok_and(|n|n<=graph_budget(s)){s.discourse["nativeMeaningResourceDeferred"]=json!({"originalSource":s.source,"originalMeaningDigest":identity,"serializedGraphGrant":graph_budget(s),"detail":"complete current semantic receipt requires larger allocation","renewableResourceBudget":true});return Ok(false);}
 if let Some(d)=s.discourse.as_object_mut(){d.remove("nativeMeaningResourceDeferred");}s.discourse[CURRENT]=record;if registered_utterance(&s.source){let _=super::goal_learning_profile::retain_current_accepted_meaning(s)?;}Ok(true)
}
fn current(s:&Interaction)->Result<Option<(MeaningGraph,Vec<String>)>,String>{
 let row=&s.discourse[CURRENT];if !valid(row,CURRENT_SCHEMA)||!record_scope_current(s,row)||row["originalUtteranceSource"]!=s.source||row["originalUtteranceSha256"]!=hash(&s.text)||row["originalMeaningDigest"]!=meaning_digest(s)?{return Ok(None);}
 let mut graph:MeaningGraph=decode(&row["graph"],"current native typed meaning graph")?;graph.validate()?;graph.set_resource_budget(graph_budget(s))?;let roots=decode::<Vec<String>>(&row["actualPrimaryRoots"],"native current meaning roots")?;
 if roots.is_empty()||roots.iter().any(|r|!graph.expressions.contains_key(r)){return Ok(None);}Ok(Some((graph,roots)))
}
/// The already admitted native query root, without duplicating answer proof
/// attachments for independent response-scope classification.
pub(super) fn accepted_query_projection(s:&Interaction)->Result<Option<(MeaningGraph,Vec<String>)>,String>{current(s)}
fn ensure_current(s:&mut Interaction)->Result<Option<(MeaningGraph,Vec<String>)>,String>{if let Some(v)=current(s)?{return Ok(Some(v));}if !admit(s)?{return Ok(None);}current(s)}
/// The exact accepted canonical graph is the actual incumbent semantic
/// engine's request input. Legacy routes remain available if a richer typed
/// graph cannot be admitted; no transformed candidate is silently executed.
pub(super) fn accepted_atoms(s:&mut Interaction)->Result<Option<Vec<Atom>>,String>{
 validate_current_context_template(s)?;
 let Some((graph,roots))=ensure_current(s)?else{return Ok(None);};let [root]=roots.as_slice()else{return Ok(None);};let Some(n)=graph.expressions.get(root)else{return Ok(None);};
 let Expression::Speech{force,content,..}=&n.expression else{return Ok(None);};
 let projected=if matches!(force,SpeechForce::Question|SpeechForce::Explain|SpeechForce::Count|SpeechForce::Alternative|SpeechForce::Assert){graph.native_atoms(root)}else if force==&SpeechForce::Goal{let Some(goal)=graph.expressions.get(content)else{return Ok(None);};if let Expression::Goal{desired,..}=&goal.expression{graph.exact_atoms(desired)}else{None}}else{None};
 let Some(projected)=projected else{return Ok(None);};let Some(original)=actual_atoms(&s.meaning["atoms"])else{return Ok(None);};
 if projected!=original{return Err("E_INTEGRITY: canonical native meaning changed admitted predicate or arguments".into());}Ok(Some(projected))
}
pub(super) fn accepted_rule(s:&mut Interaction)->Result<Option<(Vec<Atom>,Atom)>,String>{
 let Some((g,roots))=ensure_current(s)?else{return Ok(None);};let [r]=roots.as_slice()else{return Ok(None);};let Some(n)=g.expressions.get(r)else{return Ok(None);};let Expression::Speech{force:SpeechForce::Assert,content,..}=&n.expression else{return Ok(None);};let Some(n)=g.expressions.get(content)else{return Ok(None);};let Expression::Conditional{guard,consequence,necessary_only:false,..}=&n.expression else{return Ok(None);};
 let Some(premises)=g.exact_atoms(guard)else{return Ok(None);};let Some(conclusions)=g.exact_atoms(consequence)else{return Ok(None);};let [head]=conclusions.as_slice()else{return Ok(None);};
 let original=actual_atoms(&s.meaning["premises"]);let old=decode::<Atom>(&s.meaning["conclusion"],"original native rule conclusion")?;
 if original.as_ref()!=Some(&premises)||*head!=old{return Err("E_INTEGRITY: canonical rule changed original scope".into());}Ok(Some((premises,head.clone())))
}
pub(super) fn accepted_milestones(s:&mut Interaction)->Result<Option<Value>,String>{
 let Some((g,roots))=ensure_current(s)?else{return Ok(None);};let [r]=roots.as_slice()else{return Ok(None);};let Some(n)=g.expressions.get(r)else{return Ok(None);};let Expression::Speech{force:SpeechForce::Goal,content,..}=&n.expression else{return Ok(None);};let Some(n)=g.expressions.get(content)else{return Ok(None);};let Expression::Goal{constraints,..}=&n.expression else{return Ok(None);};if constraints.is_empty(){return Ok(None);}
 let rows=constraints.iter().map(|r|g.exact_atoms(r)).collect::<Option<Vec<_>>>();let Some(rows)=rows else{return Ok(None);};let value=json!(rows);if value!=s.meaning["orderedMilestones"]{return Err("E_INTEGRITY: canonical milestone scope changed".into());}Ok(Some(value))
}
fn proof_rows(answer:&Value)->Vec<&Value>{
 let mut rows=answer["solutions"].as_array().into_iter().flatten().collect::<Vec<_>>();
 if answer["answerInvariantAcrossCompleteReadings"]==true{rows.extend(answer["typedQualifiedRelationBindings"].as_array().into_iter().flatten().map(|r|&r["actualJoinedRelationBinding"]));}
 rows
}
fn add_factorized_answers(s:&Interaction,g:&mut MeaningGraph,root:&str,pin:&str)->Result<bool,String>{
 let factor=&s.answers["actualFactorizedJointAnswer"];
 if factor["actualIndependentComponentsNotCartesianExpanded"]!=true||factor["actualJointSolutionsNotInvented"]!=true||factor["actualOriginalMeaning"]!=s.meaning["actualFactorizedJointDiscourse"]{return Ok(false);}
 let Some(atoms)=actual_atoms(&s.meaning["atoms"])else{return Ok(false);};let Some(groups)=factor["actualOriginalQueryComponents"].as_array()else{return Ok(false);};let Some(answers)=factor["actualVerifiedComponentAnswers"].as_array()else{return Ok(false);};if groups.len()!=answers.len(){return Err("E_INTEGRITY: factorized answer scope extent".into());}
 let mut all_indices=BTreeSet::new();let mut validated=Vec::<Vec<usize>>::new();
 for group in groups{let indices=group.as_array().ok_or("E_INTEGRITY: factorized query component")?.iter().map(|v|v.as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v<atoms.len()).ok_or("E_INTEGRITY: original factorized clause identity")).collect::<Result<Vec<_>,_>>()?;
  if indices.is_empty()||indices.iter().any(|i|!all_indices.insert(*i)){return Err("E_INTEGRITY: overlapping factorized query groups".into());}validated.push(indices);
 }
 if all_indices.len()!=atoms.len(){return Err("E_INTEGRITY: factorized proof omitted original query components".into());}
 for(indices,answer)in validated.iter().zip(answers){
  let group=indices.iter().map(|&i|atoms[i].clone()).collect::<Vec<_>>();let scoped=scope(s,ScopeMode::NativeContext,&s.source,&digest("control.meaning.factorized-query-binding",&json!([s.source,indices]))?,&s.language,s.time)?;
  let questions=atoms_expression(g,&scoped,&group,Qualification::NativeAdmittedMeaning,pin)?;
  let query=expr(g,&scoped,Expression::Speech{force:SpeechForce::Question,content:questions,original_act:"factorized-independent-original-query-component".into()},Qualification::NativeAdmittedMeaning,pin)?;
  g.link(root,&query,ContextLinkKind::SourceDependency,BTreeSet::from([pin.into()]))?;
  if answer["closureComplete"]!=true{continue;}
  for solution in proof_rows(answer){
   let bindings=decode::<Bindings>(&solution["bindings"],"native independent component binding")?;
   let grounded=group.iter().map(|a|semantic::substitute_atom(a,&bindings)).collect::<Result<Vec<_>,_>>()?;
   if grounded.iter().any(|a|a.validate(true).is_err()){continue;}
   let mut claims=vec![];let mut proof_keys=BTreeSet::new();
   for witness in solution["evidence"].as_array().into_iter().flatten(){let Ok(atom)=decode::<Atom>(&witness["atom"],"actual factorized proof proposition")else{continue;};if !grounded.contains(&atom){continue;}
    let id=g.add_atom(&scoped,&atom,pin,Qualification::ProofBacked)?;
    if g.attach_live_proof(&id,witness,&s.knowledge,s.time)?{proof_keys.insert(atom.key());if !claims.contains(&id){claims.push(id);}}
   }
   if grounded.iter().any(|a|!proof_keys.contains(&a.key())){continue;}
   let content=g.add_conjunction(&scoped,claims,Qualification::ProofBacked,pin)?;
   let result=expr(g,&scoped,Expression::Answer{content,original_query:query.clone(),bindings},Qualification::ProofBacked,pin)?;
   g.link(&query,&result,ContextLinkKind::DerivedFrom,BTreeSet::from([pin.into()]))?;
  }
 }Ok(true)
}
/// An exact owner lexical definition stays a relation between two
/// source-attributed expressions. It is not a native world rule.
fn owner_definition_pin(s:&Interaction,g:&mut MeaningGraph,record:&Value)->Result<Option<String>,String>{
 if !dialogue::retained_owner_definition_record(s,record){return Ok(None);}
 let (Some(root),Some(text),Some(receipt))=(record["originalSource"].as_str(),record["originalOwnerUtterance"].as_str(),record["digest"].as_str())else{return Ok(None);};
 let span=record["originalUtteranceByteSpan"][0].as_u64().zip(record["originalUtteranceByteSpan"][1].as_u64()).filter(|(a,b)|b.saturating_sub(*a)==text.len()as u64).map(|(a,b)|[a,b]);
 let pin=SourcePin{root:root.into(),modality:Modality::OwnerUtterance,sha256:Some(hash(text)),sha256_kind:Some("original-utterance-bytes".into()),scope_digest:Some(receipt.into()),original_byte_span:span,original_time_interval_us:None,model_revision:None,receipt_digest:Some(receipt.into())};
 Ok(Some(g.add_source(pin)?))
}
fn owner_definition_expression(s:&Interaction,g:&mut MeaningGraph,record:&Value)->Result<Option<String>,String>{
 if !dialogue::validated_owner_definition(s,record){return Ok(None);}let Some(pin)=owner_definition_pin(s,g,record)?else{return Ok(None);};let p=&record["actualSourceDefinitionProgram"];let mut source_dependencies=BTreeSet::from([pin.clone()]);for reference in p["actualConstituentOwnerDefinitionRefs"].as_array().into_iter().flatten(){let Some(original)=dialogue::original_owner_definition_reference(s,reference)else{return Ok(None);};let Some(reference_pin)=owner_definition_pin(s,g,&original)?else{return Ok(None);};source_dependencies.insert(reference_pin);}let Some(predicate)=record["semanticPredicate"].as_str()else{return Ok(None);};
 let roles=p["originalRoleBindings"].as_array().ok_or("E_INTEGRITY: source owner role definition")?;let mut arguments=Vec::new();for(i,row)in roles.iter().enumerate(){if row["slot"].as_u64()!=Some(i as u64){return Ok(None);}arguments.push(if row["binding"]=="fixed"{row["fixedValue"].clone()}else{json!({"var":format!("defined_role_{i}")})});}
 let original=Atom{predicate:predicate.into(),arguments,negative:false};let Some(body)=dialogue::owner_definition_expansion(s,record,&original)?else{return Ok(None);};
 let binder=digest("control.meaning.owner-definition-binder",&json!([record["originalSource"],record["digest"]]))?;
 let mut sc=scope(s,ScopeMode::SourceAttributed,record["originalSource"].as_str().unwrap_or(""),&binder,record["language"].as_str().unwrap_or("en"),None)?;sc.project_identity=record["actualSourceProjectIdentity"].as_str().map(str::to_owned);
 let before=g.add_atom(&sc,&original,&pin,Qualification::SourceAttributed)?;let after=atoms_expression(g,&sc,&body,Qualification::SourceAttributed,&pin)?;let mapping=g.add_expression(&sc,Expression::RoleEquivalence{original:before,projected:after,original_mapping_digest:digest("control.meaning.owner-definition-expression",p)?,source_disjoint_qualified:false},Qualification::SourceAttributed,source_dependencies)?;
 Ok(Some(mapping))
}
/// Source-definition evaluation links actual current constituent proof
/// evidence to the conditional/attributed query, never attaches those
/// proofs to the original opaque relation as if directly observed.
fn attach_owner_definition_target_proof(s:&Interaction,g:&mut MeaningGraph,scope:&ContextScope,native:&ContextScope,mapping:&str,target:&[Atom],proof:&Value,pins:&BTreeSet<String>,owner:&str,joint_qualified:bool)->Result<(),String>{
 if proof["closureComplete"]!=true||proof["absenceIsFalse"]!=false||!s.knowledge.query_complete(target){return Ok(());}
 if joint_qualified{for solution in proof_rows(proof){let Ok(bindings)=decode::<Bindings>(&solution["bindings"],"native owner definition binding")else{continue;};let grounded=target.iter().map(|a|semantic::substitute_atom(a,&bindings)).collect::<Result<Vec<_>,_>>()?;
  if grounded.iter().any(|a|a.validate(true).is_err()){continue;}let mut claims=vec![];let mut checked=BTreeSet::new();
  for w in solution["evidence"].as_array().into_iter().flatten(){let Ok(atom)=decode::<Atom>(&w["atom"],"actual owner definition constituent")else{continue;};if !grounded.contains(&atom){continue;}let claim=g.add_atom(native,&atom,owner,Qualification::ProofBacked)?;if g.attach_live_proof(&claim,w,&s.knowledge,s.time)?{checked.insert(atom.key());claims.push(claim);}}
  if grounded.iter().any(|a|!checked.contains(&a.key())){continue;}
  let projected=atoms_expression(g,scope,&grounded,Qualification::SourceAttributed,owner)?;let answer=g.add_expression(scope,Expression::Answer{content:projected,original_query:mapping.into(),bindings},Qualification::SourceAttributed,pins.clone())?;
  g.link(mapping,&answer,ContextLinkKind::DerivedFrom,pins.clone())?;for claim in claims{g.link(&answer,&claim,ContextLinkKind::SupportingEvidence,pins.clone())?;}
 }}
 for row in proof["conjuncts"].as_array().into_iter().flatten(){let Ok(query)=decode::<Atom>(&row["query"],"exact source definition query conjunct")else{continue;};if !target.contains(&query){continue;}for side in ["positive","negative"]{let requested=if side=="positive"{query.clone()}else{query.opposite()};for witness in row[side].as_array().into_iter().flatten(){let Ok(atom)=decode::<Atom>(&witness["atom"],"actual independent definition constituent")else{continue;};let mut bindings=Bindings::new();if atom.validate(true).is_err()||!semantic::unify_atom(&requested,&atom,&mut bindings)?||semantic::substitute_atom(&requested,&bindings)?!=atom{continue;}let claim=g.add_atom(native,&atom,owner,Qualification::ProofBacked)?;if g.attach_live_proof(&claim,witness,&s.knowledge,s.time)?{g.link(mapping,&claim,if side=="positive"{ContextLinkKind::SupportingEvidence}else{ContextLinkKind::ContraryEvidence},pins.clone())?;}}}}
 Ok(())
}
fn add_owner_definition_proof(s:&Interaction,g:&mut MeaningGraph,root:&str,owner:&str)->Result<(),String>{
 let receipt=&s.answers["sourceOwnerDefinedRelationQuery"];if receipt["originalSemanticQueryNotReplaced"]!=true||receipt["worldFactsAsserted"]!=false||receipt["actualTargetProof"]["closureComplete"]!=true{return Ok(());}
 let Some(original)=actual_atoms(&receipt["actualOriginalQuery"])else{return Ok(());};let Some(target)=actual_atoms(&receipt["actualExpandedQuery"])else{return Ok(());};if actual_atoms(&s.meaning["atoms"]).as_ref()!=Some(&original){return Ok(());}
 let closure=&receipt["actualDefinitionClosureReceipt"];let Some((verified_target,records,unresolved_scopes))=dialogue::validate_owner_definition_closure(s,closure)?else{return Ok(());};
 if verified_target!=target||closure["body"]["actualOriginalQuery"]!=json!(original)||closure["body"]["actualDefinitionWitnesses"]!=receipt["actualOwnerDefinitionWitnesses"]{return Ok(());}
 let complete=closure["body"]["actualDefinitionClosureFullyEstablished"]==true;if receipt["actualCompleteOriginalDefinitionScopeEstablished"]!=json!(complete){return Ok(());}
 let mut source_pins=BTreeSet::from([owner.into()]);let mut definitions=vec![];for record in &records{let Some(pin)=owner_definition_pin(s,g,record)?else{return Ok(());};source_pins.insert(pin);if let Some(source)=owner_definition_expression(s,g,record)?{definitions.push(source);}}
 let binder=digest("control.meaning.owner-defined-query-binder",&json!([s.source,original,target,source_pins,closure["digest"]]))?;let sc=scope(s,ScopeMode::SourceAttributed,&s.source,&binder,&s.language,s.time)?;
 let native=scope(s,ScopeMode::NativeContext,&s.source,&binder,&s.language,s.time)?;let proof=&receipt["actualTargetProof"];
 let is_alternative=s.meaning["act"]=="alternative-query";let roots=closure["body"]["actualRootExpressionScopes"].as_array().ok_or("E_INTEGRITY: original definition expression root scopes")?;
 if is_alternative{
  let Some(alternatives)=proof["actualIndependentAlternativeProofs"].as_array()else{return Ok(());};if alternatives.len()!=original.len()||roots.len()!=original.len(){return Ok(());}
  let mut arms=vec![];for (i,((arm_atom,scope_row),actual)) in original.iter().zip(roots).zip(alternatives).enumerate(){
   let Some(leaf_atoms)=actual_atoms(&scope_row["actualConjunctiveLeafAtoms"])else{return Ok(());};if actual["actualOriginalRootOrdinal"].as_u64()!=Some(i as u64)||actual["actualOriginalOwnerQueryAtom"]!=json!(arm_atom)||actual["actualConjunctiveLeafAtoms"]!=json!(leaf_atoms)||actual["actualDefinitionScopeComplete"]!=scope_row["actualRootDefinitionScopeComplete"]{return Ok(());}
   let before=g.add_atom(&sc,arm_atom,owner,Qualification::SourceAttributed)?;let after=atoms_expression(g,&sc,&leaf_atoms,Qualification::SourceAttributed,owner)?;
   let arm_complete=scope_row["actualRootDefinitionScopeComplete"]==true;let arm=if arm_complete{g.add_expression(&sc,Expression::RoleEquivalence{original:before,projected:after,original_mapping_digest:digest("control.meaning.owner-definition-alternative-arm",&json!([closure["digest"],i]))?,source_disjoint_qualified:false},Qualification::SourceAttributed,source_pins.clone())?}else{let gap=g.add_expression(&sc,Expression::Unresolved{original_scope_digest:digest("control.meaning.owner-definition-incomplete-alternative",scope_row)?,reason:"source owner definition constituent scope unresolved".into()},Qualification::Unresolved,source_pins.clone())?;g.link(&gap,&before,ContextLinkKind::SourceDependency,source_pins.clone())?;g.link(&gap,&after,ContextLinkKind::SourceDependency,source_pins.clone())?;gap};
   attach_owner_definition_target_proof(s,g,&sc,&native,&arm,&leaf_atoms,&actual["actualDefinitionProof"],&source_pins,owner,arm_complete)?;arms.push(arm);
  }
  let mapping=if arms.len()==1{arms.pop().unwrap()}else{g.add_expression(&sc,Expression::Any{children:arms},Qualification::SourceAttributed,source_pins.clone())?};
  g.link(root,&mapping,ContextLinkKind::SourceDependency,source_pins.clone())?;for definition in definitions{g.link(&mapping,&definition,ContextLinkKind::SourceDependency,source_pins.clone())?;}
 }else{
  let before=atoms_expression(g,&sc,&original,Qualification::SourceAttributed,owner)?;let after=atoms_expression(g,&sc,&target,Qualification::SourceAttributed,owner)?;
  let mapping=if complete{g.add_expression(&sc,Expression::RoleEquivalence{original:before,projected:after,original_mapping_digest:digest("control.meaning.owner-definition-current-mapping",&closure["digest"])?,source_disjoint_qualified:false},Qualification::SourceAttributed,source_pins.clone())?}
   else{let gap=g.add_expression(&sc,Expression::Unresolved{original_scope_digest:digest("control.meaning.incomplete-owner-definition-closure",&json!([closure["digest"],unresolved_scopes]))?,reason:"source owner definition dependency or role scope unresolved".into()},Qualification::Unresolved,source_pins.clone())?;g.link(&gap,&before,ContextLinkKind::SourceDependency,source_pins.clone())?;g.link(&gap,&after,ContextLinkKind::SourceDependency,source_pins.clone())?;gap};
  g.link(root,&mapping,ContextLinkKind::SourceDependency,source_pins.clone())?;for definition in definitions{g.link(&mapping,&definition,ContextLinkKind::SourceDependency,source_pins.clone())?;}
  attach_owner_definition_target_proof(s,g,&sc,&native,&mapping,&target,proof,&source_pins,owner,complete)?;
 }
 Ok(())
}
/// Native comparison cell proofs stay independently scoped to the
/// requested entity and original relation-role dimension. No absence is
/// transformed into a difference, and no new world claim is asserted.
fn add_actual_comparison_proof(s:&Interaction,g:&mut MeaningGraph,root:&str,owner:&str)->Result<(),String>{
 let Some(cells)=s.answers["actualComparisonCells"].as_array()else{return Ok(());};let Some(families)=s.answers["actualComparisonSourceRoleDimensions"].as_array()else{return Ok(());};let Some(entities)=s.answers["actualComparedEntities"].as_array()else{return Ok(());};
 if s.meaning["actualOriginalContextOperation"]["operation"]!="compare"||s.meaning["actualIndirectContrastRoleContexts"]!=json!(entities){return Ok(());}
 let binder=digest("control.meaning.source-context-comparison",&json!([s.source,s.time]))?;
 let native=scope(s,ScopeMode::NativeContext,&s.source,&binder,&s.language,s.time)?;let attributed=scope(s,ScopeMode::SourceAttributed,&s.source,&binder,&s.language,s.time)?;
 let mut dimension_pins=BTreeMap::<usize,BTreeSet<String>>::new();
 for (i,family) in families.iter().enumerate(){let mut pins=BTreeSet::from([owner.into()]);let mut valid=true;for witness in family["sourceWitnesses"].as_array().into_iter().flatten(){let Some(source)=witness["actualOriginalSource"].as_str()else{valid=false;break;};
  let Some(group)=dialogue::comparison_context_source_group(s,source,&witness["actualOriginalSourceSpan"],&witness["actualOriginalProposition"])else{valid=false;break;};
  let span=decode::<[u64;2]>(&group["actualOriginalSourceSpan"],"context comparison original source span").ok();let receipt=digest("control.meaning.context-comparison-proposition-source",&group)?;
  let pin=SourcePin{root:source.into(),modality:Modality::OwnerUtterance,sha256:None,sha256_kind:None,scope_digest:Some(receipt.clone()),original_byte_span:span,original_time_interval_us:None,model_revision:None,receipt_digest:Some(receipt)};
  pins.insert(g.add_source(pin)?);
 }if valid{dimension_pins.insert(i,pins);}}
 for cell in cells{let Some((i,j,k))=cell["dimension"].as_u64().zip(cell["tuple"].as_u64()).zip(cell["entity"].as_u64()).map(|((i,j),k)|(i as usize,j as usize,k as usize))else{continue;};
  let (Some(family),Some(entity),Some(pins))=(families.get(i),entities.get(k),dimension_pins.get(&i))else{continue;};
  let Ok(mut args)=decode::<Vec<Value>>(&family["tuples"][j],"actual scoped comparison tuple")else{continue;};let Some(slot)=family["role"].as_u64().map(|n|n as usize).filter(|n|*n<=args.len())else{continue;};let Some(predicate)=family["predicate"].as_str()else{continue;};args.insert(slot,entity["actualCanonicalSourceEntity"].clone());let expected=Atom{predicate:predicate.into(),arguments:args,negative:false};
  if cell["actualComparedAtom"]!=json!(expected)||expected.validate(true).is_err(){continue;}let proof=&cell["actualCurrentProof"];if proof["closureComplete"]!=true||proof["query"]!=json!(expected)||proof["status"]!=cell["actualCurrentStatus"]{continue;}
  let projection=g.add_atom(&attributed,&expected,owner,Qualification::SourceAttributed)?;g.require_source_dependencies(&projection,pins)?;g.link(root,&projection,ContextLinkKind::SourceDependency,pins.clone())?;
  for side in ["positive","negative"]{let requested=if side=="positive"{expected.clone()}else{expected.opposite()};for witness in proof[side].as_array().into_iter().flatten(){if witness["atom"]!=json!(requested){continue;}let actual=g.add_atom(&native,&requested,owner,Qualification::ProofBacked)?;if g.attach_live_proof(&actual,witness,&s.knowledge,s.time)?{g.link(&projection,&actual,if side=="positive"{ContextLinkKind::SupportingEvidence}else{ContextLinkKind::ContraryEvidence},pins.clone())?;}}}
 }
 Ok(())
}
/// A selected original contextual cohort remains attribution, even if a
/// later current proof verifies, contradicts, or withdraws its content.
fn contextual_source_group(s:&Interaction,g:&mut MeaningGraph,group:&Value)->Result<Option<(String,String,Vec<Atom>,Option<i64>)>,String>{
 let Some(source)=group["actualOriginalSource"].as_str().filter(|v|registered_utterance(v))else{return Ok(None);};if !dialogue::contextual_proposition_group_available(s,group){return Ok(None);}let Some(rows)=group["actualGroundedPropositions"].as_array()else{return Ok(None);};let mut atoms=vec![];
 for row in rows{let Ok(atom)=decode::<Atom>(&row["atom"],"actual original contextual proposition")else{return Ok(None);};if atom.validate(true).is_err(){return Ok(None);}if !atoms.contains(&atom){atoms.push(atom);}}
 if atoms.is_empty(){return Ok(None);}let span=decode::<[u64;2]>(&group["actualOriginalSourceSpan"],"contextual original source span").ok();let time=decode::<Option<i64>>(&group["originalQuestionTime"],"original contextual proposition time")?;let receipt=digest("control.meaning.original-proposition-context",group)?;
 let pin=g.add_source(SourcePin{root:source.into(),modality:Modality::OwnerUtterance,sha256:None,sha256_kind:None,scope_digest:Some(receipt.clone()),original_byte_span:span,original_time_interval_us:None,model_revision:None,receipt_digest:Some(receipt)})?;
 Ok(Some((source.into(),pin,atoms,time)))
}
fn actual_consequence_dependency(s:&Interaction,atom:&Atom,witness:&Value,original:&[Atom],time:Option<i64>)->bool{
 if witness["actualConsequenceAtom"]!=json!(atom)||witness["nativeProofDependencyFromPriorProposition"]!=true||witness["actualConclusionTime"]!=json!(time){return false;}let Some(id)=witness["actualDerivationBelief"].as_str()else{return false;};
 let Some((_,belief))=s.knowledge.beliefs.iter().enumerate().find_map(|(i,b)|b.as_ref().filter(|b|b.id==id&&b.atom==*atom&&!b.epistemic.conditional()&&b.valid.contains(time)&&json!(b.sources)==witness["actualSourceRoots"]&&b.rule.is_some()).map(|b|(i,b)))else{return false;};
 let mut pending=belief.parents.clone();let mut seen=BTreeSet::new();while let Some(slot)=pending.pop(){if !seen.insert(slot){continue;}let Some(parent)=s.knowledge.beliefs.get(slot).and_then(Option::as_ref)else{return false;};if parent.epistemic.conditional()||!parent.valid.contains(time){return false;}if original.contains(&parent.atom){return true;}pending.extend(parent.parents.iter().copied());}false
}
fn add_contextual_proofs(s:&Interaction,g:&mut MeaningGraph,root:&str,owner:&str,selected:Option<&[usize]>)->Result<(),String>{
 let Some(groups)=s.meaning["actualRetainedPropositionGroups"].as_array()else{return Ok(());};let Some(rows)=s.answers["actualContextualProofQueryScopes"].as_array()else{return Ok(());};
 if s.meaning["actualResumableContextualProofAgenda"]!=true{return Ok(());}
 let mut validated_groups=BTreeMap::<usize,(String,Vec<Atom>,Option<i64>)>::new();
 for (i,row) in rows.iter().enumerate().filter(|(i,_)|selected.is_none_or(|sel|sel.contains(i))){
  if row["actualIndependentSourceAndTimeScope"]!=true||row["answer"]["closureComplete"]!=true{return Err("E_INTEGRITY: contextual proof scope not completed".into());}
  let mode=row["mode"].as_str().unwrap_or("");let time=decode::<Option<i64>>(&row["time"],"actual contextual proof scope time")?;let indices=decode::<Vec<usize>>(&row["originalGroupIndices"],"actual original proposition group indices")?;let Some(atoms)=actual_atoms(&row["atoms"])else{return Err("E_INTEGRITY: contextual proof atom scope".into());};
  let task=json!({"groupIndices":indices,"time":time,"mode":mode,"atoms":atoms,"derived":row["actualDerivedConsequenceWitnesses"]});let expected=digest("control.contextual-proof-scope",&json!([s.source,i,task]))?;if row["actualScopeIdentity"]!=expected{return Err("E_INTEGRITY: contextual proof scope identity".into());}
  let mut originals=Vec::new();let mut pins=BTreeSet::from([owner.into()]);let mut original_times=BTreeSet::new();for index in &indices{if !validated_groups.contains_key(index){let Some(group)=groups.get(*index)else{return Err("E_INTEGRITY: contextual proof original group missing".into());};let Some((_,pin,group_atoms,original_time))=contextual_source_group(s,g,group)?else{return Err("E_CONTINUATION: contextual proof original source no longer retained".into());};validated_groups.insert(*index,(pin,group_atoms,original_time));}let (pin,group_atoms,original_time)=&validated_groups[index];pins.insert(pin.clone());original_times.insert(*original_time);for atom in group_atoms{if !originals.contains(atom){originals.push(atom.clone());}}}
  if originals.is_empty(){return Err("E_SCOPE: empty original contextual source scope".into());}
  if mode=="derived-consequence"{let Some(witnesses)=row["actualDerivedConsequenceWitnesses"].as_array()else{return Err("E_INTEGRITY: actual consequence witnesses".into());};if atoms.iter().any(|a|!witnesses.iter().any(|w|actual_consequence_dependency(s,a,w,&originals,time))){return Err("E_PROOF: contextual consequence not derived from original proposition".into());}}
  else if !matches!(mode,"current-question-time"|"retained-original-time"|"retained-and-current")||atoms!=originals||matches!(mode,"current-question-time"|"retained-and-current")&&time!=s.time||matches!(mode,"retained-original-time"|"retained-and-current")&&!original_times.contains(&time){return Err("E_SCOPE: contextual query changed original roles or time".into());}
  let binder=digest("control.meaning.contextual-proof-scope-binding",&json!([s.source,row["actualScopeIdentity"]]))?;let sc=scope(s,ScopeMode::NativeContext,&s.source,&binder,&s.language,time)?;
  let content=atoms_expression(g,&sc,&atoms,Qualification::NativeAdmittedMeaning,owner)?;let query=g.add_expression(&sc,Expression::Speech{force:SpeechForce::Question,content,original_act:"source-contextual-proof-query".into()},Qualification::NativeAdmittedMeaning,pins.clone())?;g.link(root,&query,ContextLinkKind::SourceDependency,pins.clone())?;
  let proof=&row["answer"];for solution in proof_rows(proof){let Ok(bindings)=decode::<Bindings>(&solution["bindings"],"native contextual proof binding")else{continue;};let expected=atoms.iter().map(|a|semantic::substitute_atom(a,&bindings)).collect::<Result<Vec<_>,_>>()?;if expected.iter().any(|a|a.validate(true).is_err()){continue;}let mut claims=vec![];let mut checked=BTreeSet::new();
   for witness in solution["evidence"].as_array().into_iter().flatten(){let Ok(atom)=decode::<Atom>(&witness["atom"],"actual contextual native proof atom")else{continue;};if !expected.contains(&atom){continue;}let claim=g.add_atom(&sc,&atom,owner,Qualification::ProofBacked)?;if g.attach_live_proof(&claim,witness,&s.knowledge,time)?{checked.insert(atom.key());claims.push(claim);}}
   if expected.iter().any(|a|!checked.contains(&a.key())){continue;}let content=g.add_conjunction(&sc,claims,Qualification::ProofBacked,owner)?;let answer=g.add_expression(&sc,Expression::Answer{content,original_query:query.clone(),bindings},Qualification::ProofBacked,pins.clone())?;g.link(&query,&answer,ContextLinkKind::DerivedFrom,pins.clone())?;
  }
  for conjunct in proof["conjuncts"].as_array().into_iter().flatten(){let Ok(original)=decode::<Atom>(&conjunct["query"],"actual source contextual conjunct scope")else{continue;};if !atoms.contains(&original){continue;}for side in ["positive","negative"]{let requested=if side=="positive"{original.clone()}else{original.opposite()};for witness in conjunct[side].as_array().into_iter().flatten(){if witness["atom"]!=json!(requested){continue;}let claim=g.add_atom(&sc,&requested,owner,Qualification::ProofBacked)?;if g.attach_live_proof(&claim,witness,&s.knowledge,time)?{g.link(&query,&claim,if side=="positive"{ContextLinkKind::SupportingEvidence}else{ContextLinkKind::ContraryEvidence},pins.clone())?;}}}}
 }
 Ok(())
}
/// Only the requested temporal part is projected while realizing it. The
/// full native answer scopes remain in the durable agenda and are retained
/// by the terminal shared observer as resources allow.
pub(super) fn contextual_response_graph(s:&mut Interaction,indices:&[usize])->Result<Option<(MeaningGraph,Vec<String>)>,String>{
 let Some((mut graph,roots))=ensure_current(s)?else{return Ok(None);};let [root]=roots.as_slice()else{return Ok(None);};let Some(owner)=graph.sources.iter().find(|(_,p)|p.root==s.source&&p.modality==Modality::OwnerUtterance).map(|(id,_)|id.clone())else{return Ok(None);};
 add_contextual_proofs(s,&mut graph,root,&owner,Some(indices))?;graph.validate()?;Ok(Some((graph,roots)))
}
fn add_actual_proofs(s:&Interaction,g:&mut MeaningGraph,roots:&[String],pin:&str)->Result<(),String>{
 if s.answers["reviewedSourceQuery"].is_object(){return Ok(());}
 if let [root]=roots{if s.answers["actualContextualProofQueryScopes"].is_array(){add_contextual_proofs(s,g,root,pin,None)?;return Ok(());}if s.answers["actualComparisonCells"].is_array(){add_actual_comparison_proof(s,g,root,pin)?;return Ok(());}if add_factorized_answers(s,g,root,pin)?{return Ok(());}}
 if s.answers["closureComplete"]!=true{return Ok(());}
 let query=roots.first().filter(|_|roots.len()==1);let Some(query)=query else{return Ok(());};
 if s.answers["sourceOwnerDefinedRelationQuery"].is_object(){add_owner_definition_proof(s,g,query,pin)?;}
 let proof_scope=scope(s,ScopeMode::NativeContext,&s.source,&digest("control.meaning.answer-binding",&json!([s.source,s.time]))?,&s.language,s.time)?;
 for row in proof_rows(&s.answers).into_iter(){
  let bindings=decode::<Bindings>(&row["bindings"],"native answer binding").unwrap_or_default();let mut claims=vec![];
  for witness in row["evidence"].as_array().into_iter().flatten(){
   let Ok(atom)=decode::<Atom>(&witness["atom"],"actual proof proposition")else{continue;};if atom.validate(true).is_err(){continue;}
   let id=g.add_atom(&proof_scope,&atom,pin,Qualification::ProofBacked)?;
   if g.attach_live_proof(&id,witness,&s.knowledge,s.time)?&&!claims.contains(&id){claims.push(id);}
  }
  if claims.is_empty(){continue;}
  let content=g.add_conjunction(&proof_scope,claims,Qualification::ProofBacked,pin)?;
  let answer=expr(g,&proof_scope,Expression::Answer{content,original_query:query.clone(),bindings},Qualification::ProofBacked,pin)?;
  g.link(query,&answer,ContextLinkKind::DerivedFrom,BTreeSet::from([pin.into()]))?;
  for typed in s.answers["typedQualifiedRelationBindings"].as_array().into_iter().flatten().filter(|v|v["actualJoinedRelationBinding"]["bindings"]==row["bindings"]){
   for assessment in typed["actualClassAssessmentsForSameBinding"].as_array().into_iter().flatten(){if assessment["status"]!="supported"{continue;}
    for membership in assessment["actualPositiveMembershipEvidence"].as_array().into_iter().flatten(){
     let Ok(atom)=decode::<Atom>(&membership["actualMembershipAtom"],"actual class qualification proposition")else{continue;};if atom.validate(true).is_err(){continue;}
     let class=g.add_atom(&proof_scope,&atom,pin,Qualification::ProofBacked)?;let mut admitted=false;
     for witness in membership["actualCurrentClassProof"]["positive"].as_array().into_iter().flatten(){admitted|=g.attach_live_proof(&class,witness,&s.knowledge,s.time)?;}
     if admitted{g.link(&answer,&class,ContextLinkKind::SupportingEvidence,BTreeSet::from([pin.into()]))?;}
    }
   }
  }
 }
 Ok(())
}
fn document_pin(receipt:&Value,docs:&Value)->Option<(SourcePin,String)>{
 let root=receipt["actualOriginalSourceRoot"].as_str()?;let sha=receipt["actualOriginalSourceSha256"].as_str()?;let scope=receipt["actualOriginalSourceScopeDigest"].as_str()?;let [a,b]=decode::<[u64;2]>(&receipt["exactOriginalClauseByteSpan"],"original document clause span").ok()?;let raw=receipt["exactOriginalClauseText"].as_str()?;
 if a>=b||receipt["exactOriginalClauseSha256"]!=hash(raw)||!docs.as_array().into_iter().flatten().any(|d|d["sourceId"]==root&&d["sourceSha256"]==sha&&d["sourceScopeDigest"]==scope&&d["originalText"].as_str().and_then(|t|t.get(a as usize..b as usize))==Some(raw)){return None;}
 Some((SourcePin{root:root.into(),modality:Modality::OriginalDocument,sha256:Some(sha.into()),sha256_kind:Some("original-document-bytes".into()),scope_digest:Some(scope.into()),original_byte_span:Some([a,b]),original_time_interval_us:None,model_revision:None,receipt_digest:Some(hash(raw))},raw.into()))
}
fn original_role_rows(scope:&Value,roles:&Value)->Vec<Value>{
 let mut out=vec![];for role in roles.as_array().into_iter().flatten(){
  let ids=role["sourceRoleScopeTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
  let mut tokens=scope["originalSourceTokens"].as_array().into_iter().flatten().filter(|n|n["tokenId"].as_u64().is_some_and(|id|ids.contains(&id))).collect::<Vec<_>>();tokens.sort_by_key(|n|n["originalSpan"][0].as_u64().unwrap_or(0));
  let label=tokens.iter().filter_map(|n|n["originalText"].as_str()).collect::<Vec<_>>().join(" ");if label.is_empty(){continue;}
  let span=tokens.first().and_then(|n|n["originalSpan"][0].as_u64()).zip(tokens.last().and_then(|n|n["originalSpan"][1].as_u64())).map(|(a,b)|json!([a,b])).unwrap_or_default();
  out.push(json!({"exactParticipantLabel":label,"originalSpan":span,"role":role["actualRoleHead"]["predictedDependencyRole"],"actualOriginalRoleWitness":role}));
 }out
}
/// Preserve the exact nested original conditional guard expression. The
/// source plan's top-level combination is not authority to flatten its
/// nested AND/OR scopes, and every independently acquired leaf must occur.
fn original_guard_tree(g:&mut MeaningGraph,sc:&ContextScope,tree:&Value,leaves:&[String],pin:&str,used:&mut BTreeSet<usize>,depth:usize)->Result<Option<String>,String>{
 if depth>leaves.len().saturating_mul(2).saturating_add(1){return Ok(None);}
 if let Some(i)=tree["guardClauseIndex"].as_u64().and_then(|v|usize::try_from(v).ok()){
  return Ok(leaves.get(i).filter(|_|used.insert(i)).cloned());
 }
 let Some(children)=tree["operands"].as_array().filter(|a|!a.is_empty())else{return Ok(None);};let mut nodes=Vec::new();
 for child in children{let Some(id)=original_guard_tree(g,sc,child,leaves,pin,used,depth+1)?else{return Ok(None);};nodes.push(id);}
 let expression=match tree["operator"].as_str(){Some("all")=>Expression::All{children:nodes},Some("any")=>Expression::Any{children:nodes},_=>return Ok(None)};
 expr(g,sc,expression,Qualification::SourceAttributed,pin).map(Some)
}
fn attributed_scope_expression(g:&mut MeaningGraph,sc:&ContextScope,meaning:&Value,pin:&str)->Result<Option<String>,String>{
 let mut expressions=vec![];
 let conditional=&meaning["actualSourceConditionalPlan"];if conditional.is_object(){
  let mut guards=vec![];for guard in conditional["originalGuardClauses"].as_array().into_iter().flatten(){
   let predicate=guard["originalPredicate"]["originalText"].as_str().unwrap_or("");let roles=guard["originalRoleWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);guards.push(source_role(g,sc,guard,pin,predicate,roles,Qualification::SourceAttributed)?);
  }
  let consequence=&conditional["originalGuardedConsequence"];let predicate=consequence["originalPredicate"]["originalText"].as_str().unwrap_or("");let roles=consequence["originalRoleWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  if !guards.is_empty()&&!predicate.is_empty(){let tree=conditional["originalGuardExpression"].clone();let mut used=BTreeSet::new();
   let guard=if tree.is_object(){original_guard_tree(g,sc,&tree,&guards,pin,&mut used,0)?.filter(|_|used.len()==guards.len())}else if guards.len()==1{guards.first().cloned()}else{None};
   if let Some(guard)=guard{let result=source_role(g,sc,consequence,pin,predicate,roles,Qualification::SourceAttributed)?;
    let qualified=conditional["completeOriginalClauseScope"]==true&&conditional["actualGuardOperator"]["originalMarkerModifiers"].as_array().is_some_and(Vec::is_empty);
    let operator=conditional["possibleGuardMeanings"].as_array().filter(|v|qualified&&v.len()==1).and_then(|v|v[0].as_str()).map(str::to_owned);
    expressions.push(expr(g,sc,Expression::Conditional{guard,consequence:result,source_operator:operator,necessary_only:conditional["possibleGuardMeanings"].as_array().is_some_and(|v|v.iter().any(|w|w=="necessary-condition"))},Qualification::SourceAttributed,pin)?);
   }else{expressions.push(unresolved(g,sc,conditional,pin,"exact original nested source guard scope unresolved")?);}
  }
 }
 for lexical in meaning["actualLexicalOperatorScopes"].as_array().into_iter().flatten(){
  let graph=&lexical["originalScopeGraph"];let matrix=&lexical["actualOriginalMatrixRoleScope"];let roles=original_role_rows(graph,&matrix["argumentRoleWitnesses"]);let predicate=lexical["originalMatrixPredicate"]["surface"].as_str().unwrap_or("");
  let content=source_role(g,sc,lexical,pin,predicate,&roles,Qualification::SourceAttributed)?;let forces=lexical["actualCandidateModalForces"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();if forces.is_empty(){continue;}
  let negation=if lexical["actualOriginalMatrixNegation"].as_array().is_some_and(|v|!v.is_empty()){vec!["matrix-operator-negated".into()]}else{vec!["none".into()]};
  let condition=if graph["scopeEdges"].as_array().is_some_and(|v|v.iter().any(|r|r["actualPredictedAttachment"]=="advcl")){Some(unresolved(g,sc,graph,pin,"source modality has condition attachment alternatives")?)}else{None};
  expressions.push(expr(g,sc,Expression::Modal{forces,content,negation_scopes:negation,condition,authority_term:None},Qualification::SourceAttributed,pin)?);
 }
 for relation in meaning["actualSourceScopeRelations"].as_array().into_iter().flatten(){
  let main=&relation["originalMainClause"];let predicate=main["originalPredicate"]["originalText"].as_str().unwrap_or("");let roles=main["originalRoleWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);if predicate.is_empty(){continue;}
  let content=source_role(g,sc,main,pin,predicate,roles,Qualification::SourceAttributed)?;
  let candidates=relation["possibleOperatorMeanings"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
  if relation["operatorKind"]=="modal-scope"&&!candidates.is_empty(){expressions.push(expr(g,sc,Expression::Modal{forces:candidates,content,negation_scopes:vec!["original-scope-not-resolved".into()],condition:None,authority_term:None},Qualification::SourceAttributed,pin)?);}
  else if let Some(predicate)=relation["originalSubordinateClause"]["originalPredicate"]["originalText"].as_str(){
   let sub=&relation["originalSubordinateClause"];let roles=sub["originalRoleWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);let other=source_role(g,sc,sub,pin,predicate,roles,Qualification::SourceAttributed)?;
   for candidate in candidates{let body=match candidate.as_str(){
    "conditional-trigger"=>Expression::Conditional{guard:other.clone(),consequence:content.clone(),source_operator:Some(candidate),necessary_only:false},
    "necessary-condition"=>Expression::Conditional{guard:other.clone(),consequence:content.clone(),source_operator:Some(candidate),necessary_only:true},
    "main-before-subordinate"=>Expression::Temporal{relation:"before".into(),left:content.clone(),right:other.clone()},
    "subordinate-before-main"=>Expression::Temporal{relation:"before".into(),left:other.clone(),right:content.clone()},
    "temporal-overlap"|"temporal-association"=>Expression::Temporal{relation:candidate,left:content.clone(),right:other.clone()},
    "subordinate-reported-explanation"=>Expression::Causal{causes:vec![other.clone()],result:content.clone(),reported_only:true,identification_receipt:None},
    _=>Expression::Unresolved{original_scope_digest:digest("control.meaning.unresolved-source-operator",relation)?,reason:format!("original operator {candidate} remains independently unresolved")},
   };expressions.push(expr(g,sc,body,Qualification::SourceAttributed,pin)?);}
  }
 }
 if expressions.is_empty(){Ok(None)}else{Ok(Some(g.add_conjunction(sc,expressions,Qualification::SourceAttributed,pin)?))}
}
fn add_documents(s:&Interaction,g:&mut MeaningGraph,owner:&str)->Result<(),String>{
 for a in super::objective_executive::evidence_contributions(s){
  add_document_plan(s,g,owner,&a["crossFormatOriginalDocumentRoleReading"])?;
  add_research_passage_meaning(s,g,&a["synthesis"]["body"])?;
 }Ok(())
}
/// Native research and the ordinary document interpreter now share the
/// same canonical semantic memory. Re-admit only exact original clauses
/// with an actual native semantic reading, never research-generated prose.
fn add_research_passage_meaning(s:&Interaction,g:&mut MeaningGraph,body:&Value)->Result<(),String>{
 if body["schema"]!="asterion.control.original-source-research-synthesis/1"||body["originalObjectiveSource"]!=s.source{return Ok(());}
 let refs=s.evidence.explanatory_document_refs()?;
 for row in body["exactOriginalPassages"].as_array().into_iter().flatten(){
    if row["sharedOriginalSemanticInterpreterUsed"]!=true||row["unresolvedOriginalPassage"]!=false||row["claimTruthEstablished"]!=false{continue;}
    let(Some(root),Some(sha),Some(source_scope),Some(raw))=(row["source"]["sourceId"].as_str(),row["source"]["sourceSha256"].as_str(),row["source"]["sourceScopeDigest"].as_str(),row["originalSpan"].as_str())else{continue;};
    let Ok([a,b])=decode::<[u64;2]>(&row["sourceSpan"],"exact researched original source span")else{continue;};
    let (Ok(start),Ok(end))=(usize::try_from(a),usize::try_from(b))else{continue;};if a>=b||row["originalSpanSha256"]!=hash(raw){continue;}
    if !refs.iter().any(|(r,p,scope,text)|*r==root&&*p==sha&&scope==source_scope&&text.get(start..end)==Some(raw)){continue;}
    let pin=SourcePin{root:root.into(),modality:Modality::OriginalDocument,sha256:Some(sha.into()),sha256_kind:Some("original-document-bytes".into()),scope_digest:Some(source_scope.into()),original_byte_span:Some([a,b]),original_time_interval_us:None,model_revision:None,receipt_digest:Some(hash(raw))};
    let pin_id=g.add_source(pin)?;let sc=scope(s,ScopeMode::SourceAttributed,root,&digest("control.meaning.document-scope-binding",&json!([root,[a,b],hash(raw)]))?,"auto",None)?;
    let meaning=if row["conditionalReading"]["act"]=="rule"{row["conditionalReading"].clone()}else if row["atoms"].as_array().is_some_and(|v|!v.is_empty()){json!({"act":"assert","atoms":row["atoms"]})}else{continue;};
    for expression in meaning_roots(s,g,&meaning,&sc,&pin_id,0)?{
        let attributed=expr(g,&sc,Expression::Attributed{content:expression,attribution:root.into()},Qualification::SourceAttributed,&pin_id)?;
        g.admit_alternative(attributed,pin_id.clone(),digest("control.meaning.original-research-native-reading",&json!([raw,meaning]))?,Admission::IndependentlyAdmitted,semantic_position(s),Some([a,b]))?;
    }
 }Ok(())
}
fn add_document_plan(s:&Interaction,g:&mut MeaningGraph,owner:&str,role:&Value)->Result<(),String>{
 if !role.is_object(){return Ok(());}
 let docs=s.evidence.explanatory_prose_documents()?;if docs.as_array().is_none_or(Vec::is_empty){return Ok(());}
 let composition=&role["actualSourceDiscourseComposition"];let mut by_key=BTreeMap::<String,Value>::new();
 for receipt in role["actualCanonicalFocusedSemanticReceipts"].as_object().into_iter().flatten().map(|(_,r)|r).chain(composition["revalidatedOriginalClauseReceipts"].as_array().into_iter().flatten()){
  let Some((pin,_))=document_pin(receipt,&docs)else{continue;};let key=json!([pin.root,pin.sha256,pin.original_byte_span,pin.receipt_digest]).to_string();by_key.entry(key).or_insert_with(||receipt.clone());
 }
 for receipt in by_key.into_values(){
  let Some((pin,raw))=document_pin(&receipt,&docs)else{continue;};let pin_id=g.add_source(pin.clone())?;
  let sc=scope(s,ScopeMode::SourceAttributed,&pin.root,&digest("control.meaning.document-scope-binding",&json!([pin.root,pin.original_byte_span,pin.receipt_digest]))?,"en",None)?;
  let reading=&receipt["actualIndependentNativeSemanticReading"];let mut contents=vec![];
  if reading.is_object()&&reading["actualSource"]==pin.root&&reading["externalEffectsAuthorized"]==false{
   let m=&reading["meaning"];if m["act"]=="source-attributed-operator-scope"{if let Some(r)=attributed_scope_expression(g,&sc,m,&pin_id)?{contents.push(r);}}
   else{contents.extend(meaning_roots(s,g,m,&sc,&pin_id,0)?);}
  }
  // An exact lexical/role receipt without semantic admission is a
  // source role alternative, never a new assertion.
  if contents.is_empty(){continue;}
  for content in contents{let root=expr(g,&sc,Expression::Attributed{content,attribution:pin.root.clone()},Qualification::SourceAttributed,&pin_id)?;
   g.admit_alternative(root,pin_id.clone(),digest("control.meaning.document-clause-admission",&json!([raw,reading]))?,Admission::IndependentlyAdmitted,semantic_position(s),pin.original_byte_span)?;
  }
 }
 let _=owner;Ok(())
}
struct VisualProofIndex<'a>{evidence:&'a super::evidence::Evidence,time:Option<i64>}
impl<'a> VisualProofIndex<'a>{
 fn new(s:&'a Interaction)->Self{Self{evidence:&s.evidence,time:s.time}}
 fn for_root<'b>(&'b self,root:&'b str)->impl Iterator<Item=&'a semantic::Fact>+'b where 'a:'b{let evidence=self.evidence;let time=self.time;evidence.original_perceptual_proof_facts().filter(move |(r,_)|*r==root).flat_map(|(_,facts)|facts.iter()).filter(move |f|!f.atom.negative&&f.valid.contains(time)&&f.sources.len()==1&&f.sources[0]==root)}
 fn valid(&self,row:&Value)->bool{
  if row["authority"]!="originalFact"{return false;}let(Some(root),Some(id),Some(digest))=(row["sourceRoot"].as_str(),row["sourceFactId"].as_str(),row["sourceFactDigest"].as_str())else{return false;};
  if self.evidence.original_perceptual_fact(root,id,self.time).is_none(){return false;}
  let proofs=self.evidence.original_visual_fact_proofs(id,&BTreeSet::from([root.to_owned()]),self.time);matches!(proofs.as_slice(),[(r,p)] if r==root&&p==digest)
 }
}
/// Exact currently selected artifact source index. The prose acquisition
/// route deliberately excludes SVG and must never be used to verify
/// visual markup spans. Hash each selected source and occurrence span once.
struct VisualArtifactIndex<'a>{sources:BTreeMap<&'a str,(&'a str,String,&'a str)>,spans:BTreeMap<(String,u64,u64),String>}
impl<'a> VisualArtifactIndex<'a>{
 fn new(s:&'a Interaction)->Result<Self,String>{let mut sources=BTreeMap::new();for(root,sha,scope,text)in s.evidence.selected_document_witnesses()?{if let Some(old)=sources.insert(root,(sha,scope.clone(),text)){if old.0!=sha||old.1!=scope||old.2!=text{return Err("E_EVIDENCE: selected artifact source root collision".into());}}}Ok(Self{sources,spans:BTreeMap::new()})}
 fn valid(&mut self,row:&Value)->bool{
  if row["authority"]!="selectedArtifactSpan"{return false;}
  let(Some(root),Some(sha),Some(scope),Some(expected))=(row["sourceRoot"].as_str(),row["sourceArtifactSha256"].as_str(),row["sourceSelectedScopeDigest"].as_str(),row["sourceByteSpanDigest"].as_str())else{return false;};
  let Some((a,b))=row["sourceByteSpan"][0].as_u64().zip(row["sourceByteSpan"][1].as_u64())else{return false;};if a>=b{return false;}
  let Some((source_sha,source_scope,text))=self.sources.get(root)else{return false;};if *source_sha!=sha||source_scope.as_str()!=scope{return false;}
  let key=(root.to_owned(),a,b);if let Some(actual)=self.spans.get(&key){return actual==expected;}
  let Some(span)=usize::try_from(a).ok().zip(usize::try_from(b).ok()).and_then(|(a,b)|text.get(a..b))else{return false;};let actual=hash(span);let matches=actual==expected;self.spans.insert(key,actual);matches
 }
 fn pin(&mut self,row:&Value)->Option<SourcePin>{if !self.valid(row){return None;}Some(SourcePin{root:row["sourceRoot"].as_str()?.into(),modality:Modality::OriginalDocument,sha256:Some(row["sourceArtifactSha256"].as_str()?.into()),sha256_kind:Some("original-selected-artifact-bytes".into()),scope_digest:Some(row["sourceSelectedScopeDigest"].as_str()?.into()),original_byte_span:decode(&row["sourceByteSpan"],"exact selected artifact byte span").ok(),original_time_interval_us:None,model_revision:None,receipt_digest:Some(row["sourceByteSpanDigest"].as_str()?.into())})}
}
fn source_measurement_ref_valid(facts:&mut VisualProofIndex,row:&Value,docs:&mut VisualArtifactIndex)->bool{match row["authority"].as_str(){Some("originalFact")=>facts.valid(row),Some("selectedArtifactSpan")=>docs.valid(row),_=>false}}
fn exact_measurement_pins(g:&mut MeaningGraph,facts:&mut VisualProofIndex,docs:&mut VisualArtifactIndex,refs:&[Value])->Result<BTreeSet<String>,String>{
 let mut pins=BTreeSet::new();for row in refs{let pin=match row["authority"].as_str(){
  Some("selectedArtifactSpan")=>docs.pin(row),
  Some("originalFact")if facts.valid(row)=>{let root=row["sourceRoot"].as_str().ok_or("E_EVIDENCE: measured fact original root")?;let sha=row["sourceFactDigest"].as_str().ok_or("E_EVIDENCE: original measured fact digest")?;Some(SourcePin{root:root.into(),modality:Modality::NativeKnowledge,sha256:None,sha256_kind:None,scope_digest:Some(digest("control.meaning.exact-measured-source-fact",row)?),original_byte_span:None,original_time_interval_us:None,model_revision:None,receipt_digest:Some(sha.into())})},_=>None
 };let Some(pin)=pin else{return Err("E_EVIDENCE: current exact scene measurement source missing".into());};pins.insert(g.add_source(pin)?);}Ok(pins)
}
fn visual_pin(facts:&mut VisualProofIndex,o:&Value,docs:&mut VisualArtifactIndex)->Option<SourcePin>{
 let root=o["sourceRoot"].as_str()?;let scope=&o["scope"];let refs=o["sourceFacts"].as_array()?;if refs.is_empty(){return None;}
 let (modality,sha,scope_digest,span,time)=match scope["kind"].as_str()?{
  "raster"=>(Modality::Image,scope["pin"].as_str()?.to_owned(),scope["coordinates"].as_str()?.to_owned(),None,None),
  "clock"=>{
   let clock=scope["clock"].as_str()?;let units=scope["units"].as_str()?;let observation=o["observationKind"].as_str().unwrap_or("");
   let pcm=o["sourceAttributes"].as_array().into_iter().flatten().find_map(|r|r["actualOriginalPcmSha256"].as_str()).or_else(||o["actualOriginalPcmSha256"].as_str());
   let audio=pcm.is_some()||matches!(observation,"reviewed-foreground-accepted-audio-envelope"|"reviewed-accepted-pcm-energy-span"|"conditional-accepted-pcm-host-clock-projection"|"reviewed-original-audio-coarse-texture-episode"|"conditional-original-audio-native-recognition-context"|"conditional-native-acoustic-activity-interval"|"conditional-native-source-turn-boundary"|"conditional-accepted-native-acoustic-prefix");
   let sha=if audio{pcm?.to_owned()}else{clock.to_owned()};
   if sha.len()!=64||!sha.bytes().all(|b|b.is_ascii_hexdigit()){return None;}
   // PCM frame coordinates and conditional device-clock projections are
   // not original presentation microsecond times. Preserve their exact
   // clock scope separately from the original media byte identity.
   let interval=if !observation.starts_with("conditional-")&&(units=="presentation-us"||audio&&units=="original-pcm-relative-us"){decode::<[i64;2]>(&json!([o["sourceInterval"]["start"],o["sourceInterval"]["end"]]),"original recording interval").ok().filter(|[a,b]|a<b)}else{None};
   (if audio{Modality::Audio}else{Modality::Video},sha,format!("{clock}:{units}"),None,interval)
  },
  "artifact"=>{let sha=scope["pin"].as_str()?.to_owned();let witness=refs.iter().find(|r|r["authority"]=="selectedArtifactSpan"&&r["sourceRoot"]==root&&r["sourceArtifactSha256"]==sha)?;
   let span=decode::<[u64;2]>(&witness["sourceByteSpan"],"original artifact span").ok()?;let scope_digest=witness["sourceSelectedScopeDigest"].as_str()?.to_owned();
   if !docs.valid(witness){return None;}
   (Modality::OriginalDocument,sha,scope_digest,Some(span),None)
  },_=>return None,
 };
 if !refs.iter().all(|r|source_measurement_ref_valid(facts,r,docs)){return None;}
 Some(SourcePin{root:root.into(),modality,sha256:Some(sha),sha256_kind:Some(match scope["kind"].as_str(){Some("raster")=>"original-source-raster-bytes",Some("clock")if modality==Modality::Audio=>"original-accepted-pcm-bytes",Some("clock")=>"original-source-timeline-receipt",_=>"original-artifact-bytes"}.into()),scope_digest:Some(scope_digest),original_byte_span:span,original_time_interval_us:time,model_revision:None,receipt_digest:Some(asterion_store::persistence::hash(&serde_json::to_vec(refs).ok()?))})
}
/// Materialize the exact proof dependency closure of the admitted source
/// objective. The complete perceptual graph remains available in the
/// scene; unrelated pair geometry is not repeatedly copied into the
/// native meaning/working memory graph merely to answer a narrow question.
#[derive(Default)]
struct VisualProofDemand{occurrences:BTreeSet<String>,relations:BTreeSet<String>,hypotheses:BTreeSet<String>}
impl VisualProofDemand{
 fn from_scene(scene:&Value)->Option<Self>{
  let objective=&scene["objectiveInterpretation"];let mut result=Self::default();
  result.occurrences.extend(objective["selectedOccurrenceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  result.relations.extend(objective["actualRelevantRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  result.hypotheses.extend(objective["actualRelevantSemanticHypothesisAssessments"].as_array().into_iter().flatten().filter_map(|row|row["actualSemanticHypothesisId"].as_str().or_else(||row["hypothesisId"].as_str())).map(str::to_owned));
  if result.occurrences.is_empty()&&result.relations.is_empty()&&result.hypotheses.is_empty(){return None;}
  // Every relevant source role alternative and counter-witness remains
  // available for the objective; never select a winning visual label by
  // proximity alone. Explicit structural links are expanded, not generic
  // pairwise disjointness/nearby geometry unrelated to the requested role.
  let relations=scene["relations"].as_object()?;let mut pending=result.relations.iter().cloned().collect::<Vec<_>>();let mut visited=BTreeSet::new();
  for h in scene["semanticHypotheses"].as_array().into_iter().flatten(){let Some(id)=h["id"].as_str()else{continue;};if !result.hypotheses.contains(id){continue;}
   result.occurrences.extend(h["subjects"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
   pending.extend(h["supportRelations"].as_array().into_iter().flatten().chain(h["counterRelations"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned));
  }
  loop{
   while let Some(id)=pending.pop(){if !visited.insert(id.clone()){continue;}let Some(row)=relations.get(&id)else{continue;};result.relations.insert(id);result.occurrences.extend([row["from"].as_str(),row["to"].as_str()].into_iter().flatten().map(str::to_owned));pending.extend(row["derivation"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
   // Preserve competing measured/explicit label attachments and direct
   // source-defined grouping where either endpoint is already demanded.
   for(id,row)in relations{if visited.contains(id){continue;}let key=row["sourceRelation"].as_str().unwrap_or("");let from=row["from"].as_str().unwrap_or("");let to=row["to"].as_str().unwrap_or("");
    if (result.occurrences.contains(from)||result.occurrences.contains(to))&&matches!(key,"source-text-candidate-region-association"|"serialized-source-projected-containment"|"serialized-source-connector-terminal"|"serialized-source-group-membership"|"source-serialized-markup-direct-membership"|"source-serialized-markup-transitive-membership"|"original-source-label-attachment"|"original-source-explicit-part-membership"){pending.push(id.clone());}
   }
   if pending.is_empty(){break;}
  }Some(result)
 }
}
fn add_visual(s:&Interaction,g:&mut MeaningGraph,_owner:&str)->Result<(),String>{
 for a in super::objective_executive::evidence_contributions(s){
  let scene=if a["sharedVisualGoalEvidence"]["actualNativeUnifiedVisualScene"].is_object(){&a["sharedVisualGoalEvidence"]["actualNativeUnifiedVisualScene"]}else{&a["actualNativeUnifiedVisualScene"]};
  let demand=VisualProofDemand::from_scene(scene);add_visual_scene(s,g,scene,demand.as_ref())?;
 }Ok(())
}
fn add_visual_scene(s:&Interaction,g:&mut MeaningGraph,scene:&Value,demand:Option<&VisualProofDemand>)->Result<BTreeMap<String,String>,String>{
 let mut relation_roots=BTreeMap::<String,String>::new();
 if scene["schema"]!="asterion.control.native-unified-perceptual-scene/1"{return Ok(relation_roots);}
 let mut docs=VisualArtifactIndex::new(s)?;let mut facts=VisualProofIndex::new(s);let mut nodes=BTreeMap::<String,(String,String,ContextScope)>::new();
 let selected=scene["objectiveInterpretation"]["selectedOccurrenceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let relation_ids=scene["objectiveInterpretation"]["actualRelevantRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let endpoints=scene["relations"].as_object().into_iter().flatten().filter(|(id,_)|relation_ids.contains(id.as_str())).flat_map(|(_,r)|[r["from"].as_str(),r["to"].as_str()].into_iter().flatten()).collect::<BTreeSet<_>>();
 let mut occ=scene["occurrences"].as_object().into_iter().flatten().collect::<Vec<_>>();occ.sort_by(|(a,_),(b,_)|(!selected.contains(a.as_str()),!endpoints.contains(a.as_str())).cmp(&(!selected.contains(b.as_str()),!endpoints.contains(b.as_str()))).then(a.cmp(b)));
 for (id,o) in occ.into_iter(){if demand.is_some_and(|d|!d.occurrences.contains(id)){continue;}let Some(source)=visual_pin(&mut facts,o,&mut docs)else{continue;};let pin=g.add_source(source.clone())?;
  let projected=o["observationKind"].as_str().is_some_and(|v|v.starts_with("conditional-"));let sc=scope(s,if projected{ScopeMode::Hypothetical}else{ScopeMode::Observation},&source.root,&digest("control.meaning.source-occurrence-binding",&json!([source.root,o["scope"]]))?,&s.language,s.time)?;
  let term=g.add_term(&sc,if o["sourceInterval"].is_object(){TermKind::Event{identity:id.clone()}}else{TermKind::Entity{canonical:json!(id)}})?;
  let receipt=digest("control.meaning.exact-source-observation",o)?;
  let mut exact_pins=exact_measurement_pins(g,&mut facts,&mut docs,o["sourceFacts"].as_array().map(Vec::as_slice).unwrap_or(&[]))?;exact_pins.insert(pin.clone());let observation=g.add_expression(&sc,Expression::SourceObservation{content:None,modality:source.modality.clone(),occurrence:Some(term.clone()),receipt_digest:receipt.clone()},if projected{Qualification::Hypothetical}else{Qualification::ObservedSourceMeasurement},exact_pins)?;
  g.admit_alternative(observation.clone(),pin.clone(),receipt,Admission::IndependentlyAdmitted,semantic_position(s),source.original_byte_span)?;relation_roots.insert(format!("occurrence:{id}"),observation);nodes.insert(id.clone(),(term,pin,sc));
 }
 // Source-scoped relation arguments refer to the same exact occurrence
 // nodes even when their coordinate/time scope differs. No cross-frame
 // physical identity is introduced by this graph.
 let relevant=scene["objectiveInterpretation"]["actualRelevantRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let mut relations=scene["relations"].as_object().into_iter().flatten().collect::<Vec<_>>();relations.sort_by(|(a,_),(b,_)|(!relevant.contains(a.as_str())).cmp(&(!relevant.contains(b.as_str()))).then(a.cmp(b)));
 for (relation_id,r) in relations.into_iter(){
  if demand.is_some_and(|d|!d.relations.contains(relation_id)){continue;}
  let(Some(a),Some(b))=(r["from"].as_str().and_then(|v|nodes.get(v)),r["to"].as_str().and_then(|v|nodes.get(v)))else{continue;};
  let refs=r["sourceFacts"].as_array().map(Vec::as_slice).unwrap_or(&[]);if refs.is_empty()||refs.iter().any(|v|!source_measurement_ref_valid(&mut facts,v,&mut docs)){continue;}
  let Some(relation)=r["relation"].as_str()else{continue;};let (left,right)=(r["from"].clone(),r["to"].clone());let predicate=format!("source-perceptual:{relation}");
  let sc=scope(s,ScopeMode::SourceAttributed,&g.sources[&a.1].root,&digest("control.meaning.source-relational-binding",&json!([a.1,b.1,r["id"]]))?,&s.language,s.time)?;
  let pred=g.add_term(&sc,TermKind::Concept{namespace:"source-perceptual".into(),identity:predicate.clone()})?;
  let atom=Atom{predicate,arguments:vec![left,right],negative:false};
  let qual=if a.2.mode==ScopeMode::Hypothetical||b.2.mode==ScopeMode::Hypothetical{Qualification::Hypothetical}else{match r["status"].as_str(){Some("measured")=>Qualification::ObservedSourceMeasurement,Some("conditional")=>Qualification::CompetingInterpretation,Some("derived"|"attributed")=>Qualification::SourceAttributed,_=>Qualification::Unresolved}};
  let mut pins=BTreeSet::from([a.1.clone(),b.1.clone()]);pins.extend(exact_measurement_pins(g,&mut facts,&mut docs,refs)?);
  let e=g.add_expression(&sc,Expression::Atom{atom,predicate_term:pred,argument_terms:vec![a.0.clone(),b.0.clone()]},qual.clone(),pins.clone())?;
  let root=g.add_expression(&sc,Expression::SourceObservation{content:Some(e),modality:g.sources[&a.1].modality.clone(),occurrence:None,receipt_digest:digest("control.meaning.exact-source-relation",r)?},qual.clone(),pins)?;
  // The relation remains a conditional interpretation of the original
  // representation. Reopen the authenticated finite pixel path or page
  // connector witness and attach the independently observed geometry and
  // endpoint occurrences as its actual proof dependencies. A mere shared
  // source pin or an unrelated competing OCR label cannot establish (or
  // invalidate) this scoped geometric relationship.
  if qual==Qualification::CompetingInterpretation&&r["relation"]=="sourceConnection"{
   let first=&scene["occurrences"][r["from"].as_str().unwrap_or("")];let second=&scene["occurrences"][r["to"].as_str().unwrap_or("")];
   let direction=super::visual_context_graph::original_connector_direction(r,first,second);
   let endpoints=match (relation_roots.get(&format!("occurrence:{}",r["from"].as_str().unwrap_or(""))),relation_roots.get(&format!("occurrence:{}",r["to"].as_str().unwrap_or("")))){(Some(x),Some(y))=>Some((x.clone(),y.clone())),_=>None};
   if let (Some(direction),Some((from,to)))=(direction,endpoints){
    if g.expressions.get(&from).is_some_and(|x|x.qualification==Qualification::ObservedSourceMeasurement)&&g.expressions.get(&to).is_some_and(|x|x.qualification==Qualification::ObservedSourceMeasurement){
     let measurement_scope=scope(s,ScopeMode::Observation,&g.sources[&a.1].root,&digest("control.meaning.original-connector-geometry-scope",&json!([r["id"],r["sourceFacts"],direction]))?,&s.language,s.time)?;
     let receipt=digest("control.meaning.revalidated-original-connector-geometry",&json!([r,first["sourceNode"],second["sourceNode"],direction]))?;
     let exact_pins=g.expressions[&root].source_pins.clone();let measurement_identity=g.add_term(&measurement_scope,TermKind::Entity{canonical:json!({"exactOriginalConnectorGeometryReceipt":receipt,"sourceRelation":r["id"]})})?;let measured=g.add_expression(&measurement_scope,Expression::SourceObservation{content:None,modality:g.sources[&a.1].modality.clone(),occurrence:Some(measurement_identity),receipt_digest:receipt.clone()},Qualification::ObservedSourceMeasurement,exact_pins.clone())?;
     g.admit_alternative(measured.clone(),a.1.clone(),receipt,Admission::IndependentlyAdmitted,semantic_position(s),None)?;
     for source in [&from,&to,&measured]{let basis=g.expressions[&root].source_pins.union(&g.expressions[source].source_pins).cloned().collect();g.link(&root,source,ContextLinkKind::SourceDependency,basis)?;}
    }
   }
  }
  relation_roots.insert(relation_id.clone(),root.clone());g.admit_alternative(root,a.1.clone(),digest("control.meaning.exact-source-relation",r)?,if qual==Qualification::CompetingInterpretation{Admission::CompetingCompleteReading}else{Admission::IndependentlyAdmitted},semantic_position(s),None)?;
  // Shared native semantic predicate forms refer to the identical source
  // occurrence IDs. Preserve actual source relation derivation rather
  // than the ordinary language route guessing a new equivalence.
  if matches!(qual,Qualification::ObservedSourceMeasurement|Qualification::SourceAttributed){
   if let Some(raw_root)=relation_roots.get(relation_id){let exact_pins=g.expressions[raw_root].source_pins.clone();
    for(predicate,reverse)in super::visual_render_review::canonical_native_relation_atoms(r){
     let(arguments,terms)=if reverse{(vec![r["to"].clone(),r["from"].clone()],vec![b.0.clone(),a.0.clone()])}else{(vec![r["from"].clone(),r["to"].clone()],vec![a.0.clone(),b.0.clone()])};
     let atom=Atom{predicate:predicate.into(),arguments,negative:false};if atom.validate(true).is_err(){continue;}
     let pt=g.add_term(&sc,TermKind::Concept{namespace:"native-predicate".into(),identity:predicate.into()})?;
     let projected=g.add_expression(&sc,Expression::Atom{atom,predicate_term:pt,argument_terms:terms},Qualification::CompetingInterpretation,exact_pins.clone())?;
     g.link(&projected,raw_root,ContextLinkKind::SourceDependency,exact_pins.clone())?;
     let d=digest("control.meaning.admitted-native-source-relation-projection",&json!([relation_id,predicate,reverse]))?;g.admit_alternative(projected,a.1.clone(),d,Admission::CompetingCompleteReading,semantic_position(s),None)?;
    }
   }
  }

 }
 for (id,r) in scene["relations"].as_object().into_iter().flatten(){let Some(from)=relation_roots.get(id)else{continue;};for dep in r["derivation"].as_array().into_iter().flatten().filter_map(Value::as_str){if let Some(to)=relation_roots.get(dep){let pins=g.expressions[from].source_pins.union(&g.expressions[to].source_pins).cloned().collect();g.link(from,to,ContextLinkKind::SourceDependency,pins)?;}}}
 // Source labels are candidates for the exact measured occurrence, never
 // the identity of a physical object. They remain typed alternative roles.
 // Independently observed original label cues refer to the exact text
 // occurrence; a printed label attached to a different region must have
 // its own structurally qualified relation before the same name is used.
 let joint=&scene["actualJointSceneInference"];
 let worlds=joint["actualCompetingWholeSceneInterpretations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let complete_worlds=!worlds.is_empty()&&joint["allAlternativeDomainsIndependentlyExcludedAndSolved"]==true&&joint["actualAlternativeInterpretationsDeferredFromPresentation"].as_u64()==Some(0);
 let original_label=|authority:&str|authority.starts_with("exact-selected-serialized-source-")||authority.starts_with("exact-original-")||authority=="original-document-text-geometry"||authority=="original-document-text-layer";
 let mut exact_labels=BTreeMap::<String,Vec<(String,BTreeSet<String>)>>::new();
 for(id,o)in scene["occurrences"].as_object().into_iter().flatten(){let Some(node)=nodes.get(id)else{continue;};
  for cue in o["sourceCues"].as_array().into_iter().flatten(){let(Some(label),Some(authority))=(cue["text"].as_str(),cue["authority"].as_str())else{continue;};if !original_label(authority)||!super::visual_context_graph::source_identity_cue_can_name(o,cue){continue;}
   let refs=cue["sourceFacts"].as_array().map(Vec::as_slice).unwrap_or(&[]);if refs.is_empty()||refs.iter().any(|r|!source_measurement_ref_valid(&mut facts,r,&mut docs)){continue;}
   let mut pins=exact_measurement_pins(g,&mut facts,&mut docs,refs)?;pins.insert(node.1.clone());exact_labels.entry(id.clone()).or_default().push((label.into(),pins));
  }
 }
 let mut attached=Vec::new();
 for(rid,r)in scene["relations"].as_object().into_iter().flatten(){
  if r["sourceRelation"]!="source-text-candidate-region-association"&&r["sourceRelation"]!="conditional original source text or symbol and projected region attachment"{continue;}
  let(Some(from),Some(to))=(r["from"].as_str(),r["to"].as_str())else{continue;};let Some(node)=nodes.get(to)else{continue;};let Some(raw_root)=relation_roots.get(rid)else{continue;};
  let structural=r["sourceAttributes"].as_array().into_iter().flatten().any(|a|a["conditionalUniqueStructurallyCorroboratedProjectedTarget"]==true&&a["physicalReferenceEstablished"]==false);
  let all_worlds=complete_worlds&&worlds.iter().all(|w|w["actualConditionalCrossModalAssignments"].as_array().into_iter().flatten().any(|a|a["actualSourceRelationId"]==*rid));
  if !structural&&!all_worlds{continue;}
  for(label,pins)in exact_labels.get(from).into_iter().flatten(){let mut pins=pins.clone();pins.extend(g.expressions[raw_root].source_pins.iter().cloned());pins.insert(node.1.clone());attached.push((to.to_owned(),label.clone(),pins));}
 }
 for(id,label,pins)in attached{exact_labels.entry(id).or_default().push((label,pins));}
 for(id,labels)in exact_labels{let Some(node)=nodes.get(&id)else{continue;};let distinct=labels.iter().map(|(s,_)|s).collect::<BTreeSet<_>>();if distinct.len()!=1{continue;}
  for(label,pins)in labels{let class=g.add_term(&node.2,TermKind::Concept{namespace:"source-perceptual-lexical-candidate".into(),identity:label.clone()})?;
   let roles=vec![SourceRole{role:"source-occurrence".into(),term:node.0.clone(),original_span:None,span_coordinate:"exact-source-occurrence".into()},SourceRole{role:"exact-original-source-label".into(),term:class,original_span:None,span_coordinate:"source-qualified-original-label".into()}];
   let d=digest("control.meaning.source-qualified-exact-occurrence-label",&json!([id,label,pins]))?;let e=g.add_expression(&node.2,Expression::SourceRole{predicate:"source-original-exact-occurrence-label".into(),roles,original_scope_digest:d.clone()},Qualification::CompetingInterpretation,pins)?;
   g.admit_alternative(e,node.1.clone(),d,Admission::CompetingCompleteReading,semantic_position(s),None)?;
  }
 }
 for r in scene["conceptCandidates"].as_array().into_iter().flatten(){if r["authority"].as_str().is_some_and(|v|v.starts_with("owner-attributed-")){continue;}let Some(node)=r["occurrence"].as_str().and_then(|id|nodes.get(id))else{continue;};let Some(label)=r["phrase"].as_str().filter(|v|!v.is_empty())else{continue;};if r["sourceFacts"].as_array().is_none_or(|v|v.is_empty()||v.iter().any(|f|!source_measurement_ref_valid(&mut facts,f,&mut docs))){continue;}
  let class=g.add_term(&node.2,TermKind::Concept{namespace:"source-perceptual-lexical-candidate".into(),identity:label.into()})?;
  let roles=vec![SourceRole{role:"source-occurrence".into(),term:node.0.clone(),original_span:None,span_coordinate:"exact-source-occurrence".into()},SourceRole{role:"candidate-source-class".into(),term:class,original_span:None,span_coordinate:"source-role-candidate".into()}];
  let mut pins=exact_measurement_pins(g,&mut facts,&mut docs,r["sourceFacts"].as_array().map(Vec::as_slice).unwrap_or(&[]))?;pins.insert(node.1.clone());let universal=complete_worlds&&r["id"].as_str().is_some_and(|id|worlds.iter().all(|w|w["actualRoleAssignments"].as_array().into_iter().flatten().any(|a|a["actualSourceOccurrenceId"]==r["occurrence"]&&a["conditionalChosenSourceRoleCandidateId"]==id)));
  let role_predicate=if universal{"source-native-all-worlds-occurrence-label"}else{"source-perceptual-concept-candidate"};
  let e=g.add_expression(&node.2,Expression::SourceRole{predicate:role_predicate.into(),roles,original_scope_digest:digest("control.meaning.source-concept-candidate",&json!([r,if universal{json!(worlds.iter().map(|w|&w["conditionalSceneInterpretationId"]).collect::<Vec<_>>())}else{Value::Null}]))?},Qualification::CompetingInterpretation,pins)?;
  g.admit_alternative(e,node.1.clone(),digest("control.meaning.source-concept-candidate",r)?,Admission::CompetingCompleteReading,semantic_position(s),None)?;
 }
 // The owner-attributed scene-role revision is a signed semantic
 // binding, distinct from measured pixels and source-class candidates.
 // Carry the actual original owner sentence and source occurrence into
 // the common graph, including a negative correction rather than merely
 // suppressing a label inside one visual-only route.
 let correction_scope=&scene["actualOwnerAttributedSourceRoleRevisionContext"];
 for r in correction_scope["actualOwnerAttributedExactSourceRoleCorrections"].as_array().into_iter().flatten(){
  if correction_scope["schema"]!="asterion.control.native-current-source-role-correction-context/1"||r["schema"]!="asterion.control.native-owner-attributed-source-role-correction/1"||r["actualOriginalSourceRoleAttributionNotPhysicalClassTruth"]!=true||r["actualSourceRoleReferenceWasUniqueWithinAdmittedContext"]!=true||r["newCaptureOrExecutionAuthorized"]!=false{continue;}
  let(Some(id),Some(label),Some(source),Some(text),Some(sha),Some(negative))=(r["actualOriginalSourceOccurrenceId"].as_str(),r["actualOwnerAttributedRolePhrase"].as_str(),r["actualOriginalOwnerUtteranceSource"].as_str(),r["actualOriginalOwnerUtterance"].as_str(),r["actualOriginalOwnerUtteranceSha256"].as_str(),r["actualOwnerAttributedRoleNegativePolarity"].as_bool())else{continue;};
  let Some(node)=nodes.get(id)else{continue;};let o=&scene["occurrences"][id];let exact_occurrence=json!([o["sourceRoot"],o["sourceNode"],o["scope"],o["sourceFacts"],o["normalizedBounds"],o["sourceInterval"]]);
  if hash(text)!=sha||r["actualOriginalSourceOccurrenceRoot"]!=o["sourceRoot"]||r["actualExactOriginalSourceFactReferences"]!=o["sourceFacts"]||r["actualExactOriginalSourceOccurrenceDigest"]!=asterion_store::persistence::hash(&serde_json::to_vec(&exact_occurrence).unwrap_or_default()){continue;}
  let refs=r["actualExactOriginalSourceFactReferences"].as_array().map(Vec::as_slice).unwrap_or(&[]);if refs.is_empty()||refs.iter().any(|f|!source_measurement_ref_valid(&mut facts,f,&mut docs)){continue;}
  let owner_pin=SourcePin{root:source.into(),modality:Modality::OwnerUtterance,sha256:Some(sha.into()),sha256_kind:Some("original-utterance-bytes".into()),scope_digest:None,original_byte_span:Some([0,text.len()as u64]),original_time_interval_us:None,model_revision:None,receipt_digest:None};
  if !super::dialogue::exact_retained_owner_source_pin(s,&owner_pin){continue;}let owner=g.add_source(owner_pin)?;
  let class=g.add_term(&node.2,TermKind::Concept{namespace:"source-perceptual-lexical-candidate".into(),identity:label.into()})?;
  let roles=vec![SourceRole{role:"source-occurrence".into(),term:node.0.clone(),original_span:None,span_coordinate:"exact-source-occurrence".into()},SourceRole{role:"exact-original-source-label".into(),term:class,original_span:None,span_coordinate:"owner-attributed-exact-source-role".into()}];
  let mut pins=exact_measurement_pins(g,&mut facts,&mut docs,refs)?;pins.insert(node.1.clone());pins.insert(owner.clone());let predicate=if negative{"source-owner-negated-occurrence-label"}else{"source-qualified-occurrence-label"};
  let d=digest("control.meaning.owner-qualified-source-role-correction",r)?;let e=g.add_expression(&node.2,Expression::SourceRole{predicate:predicate.into(),roles,original_scope_digest:d.clone()},Qualification::SourceAttributed,pins)?;
  g.admit_alternative(e,owner,d,Admission::IndependentlyAdmitted,semantic_position(s),None)?;
 }
 for r in scene["semanticHypotheses"].as_array().into_iter().flatten(){
  if demand.is_some_and(|d|r["id"].as_str().is_none_or(|id|!d.hypotheses.contains(id))){continue;}
  let Some(subjects)=r["subjects"].as_array()else{continue;};let terms=subjects.iter().map(|v|v.as_str().and_then(|id|nodes.get(id))).collect::<Option<Vec<_>>>();let Some(terms)=terms else{continue;};let Some(first)=terms.first()else{continue;};
  let refs=r["sourceFacts"].as_array().map(Vec::as_slice).unwrap_or(&[]);if refs.is_empty()||refs.iter().any(|v|!source_measurement_ref_valid(&mut facts,v,&mut docs)){continue;}
  let Some(predicate)=r["predicate"].as_str().filter(|v|!v.is_empty())else{continue;};let predicate=format!("source-perceptual-hypothesis:{predicate}");
  let sc=scope(s,ScopeMode::SourceAttributed,&g.sources[&first.1].root,&digest("control.meaning.source-visual-hypothesis-binding",&json!([r["alternativeGroup"],r["id"]]))?,&s.language,s.time)?;let pred=g.add_term(&sc,TermKind::Concept{namespace:"source-perceptual-hypothesis".into(),identity:predicate.clone()})?;
  let atom=Atom{predicate,arguments:subjects.clone(),negative:r["negative"]==true};let mut pins=terms.iter().map(|t|t.1.clone()).collect::<BTreeSet<_>>();pins.extend(exact_measurement_pins(g,&mut facts,&mut docs,refs)?);
  let e=g.add_expression(&sc,Expression::Atom{atom,predicate_term:pred,argument_terms:terms.iter().map(|t|t.0.clone()).collect()},Qualification::CompetingInterpretation,pins)?;
  for (field,kind) in [("supportRelations",ContextLinkKind::SupportingEvidence),("counterRelations",ContextLinkKind::ContraryEvidence)]{for relation in r[field].as_array().into_iter().flatten().filter_map(Value::as_str){if let Some(target)=relation_roots.get(relation){let pins=g.expressions[&e].source_pins.union(&g.expressions[target].source_pins).cloned().collect();g.link(&e,target,kind.clone(),pins)?;}}}
  if let Some(id)=r["id"].as_str(){relation_roots.insert(id.into(),e.clone());}
  g.admit_alternative(e,first.1.clone(),digest("control.meaning.source-visual-hypothesis",r)?,Admission::CompetingCompleteReading,semantic_position(s),None)?;
 }
 // Each distinct original human obligation gets its own source-bound
 // interpretation and proof dependency set. Observing a relationship
 // never by itself establishes that it answers the intended question.
 for (index,row) in scene["objectiveInterpretation"]["actualExplicitSourceObligationAnswers"].as_array().into_iter().flatten().enumerate(){
  let (Some(a),Some(b))=(row["actualOriginalObjectiveSpan"][0].as_u64(),row["actualOriginalObjectiveSpan"][1].as_u64())else{continue;};
  let (Ok(start),Ok(end))=(usize::try_from(a),usize::try_from(b))else{continue;};
  let Some(raw)=s.text.get(start..end).filter(|v|!v.is_empty())else{continue;};
  if row["actualOriginalObjectiveClause"]!=raw||row["actualOriginalObjectiveClauseSha256"]!=asterion_store::persistence::hash(raw.as_bytes()){continue;}
  let exact_span=[s.source_text_origin_offset.checked_add(a).ok_or("E_RESOURCE: visual source span")?,s.source_text_origin_offset.checked_add(b).ok_or("E_RESOURCE: visual source span")?];
  let owner=g.add_source(owner_pin(s,Some(exact_span)))?;
  let binder=digest("control.meaning.original-visual-obligation",&json!([s.source,exact_span,row["actualAcquiredObligationKind"],index]))?;
  let sc=scope(s,ScopeMode::SourceAttributed,&s.source,&binder,&s.language,s.time)?;
  let text=g.add_term(&sc,TermKind::Literal{value:json!(raw)})?;
  let mut roles=vec![SourceRole{role:"original-request-scope".into(),term:text,original_span:Some(exact_span),span_coordinate:"original-utterance-byte-span".into()}];
  let operation=row["actualAcquiredObligationKind"].as_str().filter(|v|!v.is_empty());
  if let Some(op)=operation{let term=g.add_term(&sc,TermKind::Concept{namespace:"source-operation-reading".into(),identity:op.into()})?;roles.push(SourceRole{role:"candidate-native-operation".into(),term,original_span:Some(exact_span),span_coordinate:"original-utterance-byte-span".into()});}
  let requested_relations=row["actualSelectedSourceRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned);
  let requested_occurrences=row["actualSelectedSourceOccurrenceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|id|format!("occurrence:{id}"));
  let required=requested_relations.chain(requested_occurrences).collect::<BTreeSet<_>>();
  let found=required.iter().filter_map(|id|relation_roots.get(id)).cloned().collect::<BTreeSet<_>>();
  let qualification=if operation.is_some()&&row["actualIntentAdmissionQualification"]=="source-structural-lexical-operation-candidate"&&!required.is_empty()&&found.len()==required.len()&&row["actualSourceObligationState"]=="source-qualified"{Qualification::CompetingInterpretation}else{Qualification::Unresolved};
  let mut pins=BTreeSet::from([owner.clone()]);for root in &found{pins.extend(g.expressions[root].source_pins.iter().cloned());}
  let e=g.add_expression(&sc,Expression::SourceRole{predicate:"original-visual-obligation-reading".into(),roles,original_scope_digest:binder.clone()},qualification.clone(),pins.clone())?;
  for dep in found{let edge_pins=g.expressions[&dep].source_pins.union(&BTreeSet::from([owner.clone()])).cloned().collect();g.link(&e,&dep,ContextLinkKind::SourceDependency,edge_pins)?;}
  g.admit_alternative(e.clone(),owner,binder,if qualification==Qualification::Unresolved{Admission::Unresolved}else{Admission::CompetingCompleteReading},semantic_position(s),Some(exact_span))?;
  relation_roots.insert(format!("obligation:{index}"),e);
 }
 Ok(relation_roots)
}
fn add_engineering(s:&Interaction,g:&mut MeaningGraph,owner:&str)->Result<(),String>{
 // These are exact requirement/architecture receipts emitted by the
 // original objective-to-program path, not generated artifacts promoted to
 // verified behavior. Work qualification remains an independently scoped
 // proposition.
 let mut graphs=super::objective_executive::evidence_contributions(s).into_iter().flat_map(|a|[&a["nativeOriginalRequirementGraph"],&a["candidate"]["nativeOriginalRequirementGraph"]]).filter(|graph|graph["body"]["originalObjectiveSha256"]==hash(&s.text)).collect::<Vec<_>>();
 if s.plan["nativeOriginalRequirementGraph"]["body"]["originalObjectiveSha256"]==hash(&s.text){graphs.push(&s.plan["nativeOriginalRequirementGraph"]);}
 for graph in graphs{add_engineering_graph(s,g,owner,graph)?;}Ok(())
}
fn add_engineering_graph(s:&Interaction,g:&mut MeaningGraph,owner:&str,graph:&Value)->Result<(),String>{
 let body=&graph["body"];if body["originalObjectiveSha256"]!=hash(&s.text){return Ok(());}
 let sc=scope(s,ScopeMode::Desired,&s.source,&digest("control.meaning.engineering-requirement-binding",body)?,&s.language,s.time)?;
 let nodes=body["originalRequirementNodes"].as_array().into_iter().flatten().collect::<Vec<_>>();let mut constraints=vec![];
 for node in nodes.into_iter(){let predicate=node["originalPredicate"].as_str().or_else(||node["predicate"].as_str()).unwrap_or("original requirement");
  let roles=node["originalArgumentRoles"].as_array().or_else(||node["argumentRoles"].as_array()).map(Vec::as_slice).unwrap_or(&[]);
  constraints.push(source_role(g,&sc,node,owner,predicate,roles,Qualification::Desired)?);}
 if constraints.is_empty(){return Ok(());}let desired=g.add_conjunction(&sc,constraints,Qualification::Desired,owner)?;
 let root=expr(g,&sc,Expression::Goal{desired,conditions:vec![],constraints:vec![]},Qualification::Desired,owner)?;
 g.admit_alternative(root,owner.into(),digest("control.meaning.actual-original-requirement-graph",graph)?,Admission::IndependentlyAdmitted,semantic_position(s),original_span(s))?;
 Ok(())
}
/// Numerical context representations participate in ordinary strategy
/// selection only after their exact historical owner-source ancestry is
/// re-opened in the same canonical meaning graph and project/lease.
pub(super) fn current_native_context_association(s:&Interaction)->Value{
 let rows=s.evidence.current_qualified_native_context_associations(&s.text);
 if rows.is_empty(){return Value::Null;}
 let Ok(Some(graph))=retained(s)else{return Value::Null;};
 let current_language=s.language.split(['-','_']).next().unwrap_or("");
 let mut accepted=BTreeMap::<String,Value>::new();
 for row in rows{
   let Some(language)=row["actualNativeSourceLanguage"].as_str()else{continue;};
   if current_language!="auto"&&!current_language.is_empty()&&language!=current_language{continue;}
   if current_language=="auto"&&row["actualCurrentLanguageEvidence"]["sourceEvidenceQualified"]!=true{continue;}
   let Some(pins)=row["actualOriginalContextSourcePins"].as_array().filter(|v|!v.is_empty())else{continue;};
   let mut seen=BTreeSet::<String>::new();
   let complete=pins.iter().all(|context|{
      let Some(id)=context["actualCanonicalSourcePinIdentity"].as_str()else{return false;};
      let Some(pin)=graph.sources.get(id)else{return false;};
      let span=decode::<[u64;2]>(&context["originalSourceSpan"],"exact numerical context source span").ok();
      pin.modality==Modality::OwnerUtterance&&Some(pin.root.as_str())==context["sourceRoot"].as_str()&&
          pin.original_byte_span==span&&pin.sha256.as_deref()==context["originalTextSha256"].as_str()&&seen.insert(id.to_owned())
   });
   if !complete{continue;}
   let Some(key)=row["actualExactCheckpointSha256"].as_str()else{continue;};
   // Same reviewed checkpoint and the same original context may be
   // attached more than once. Conflicting receipts are not extra evidence.
   if let Some(old)=accepted.get(key){if old!=&row{accepted.insert(key.to_owned(),Value::Null);}continue;}
   accepted.insert(key.to_owned(),row);
 }
 let mut observations=vec![];let mut total=0.;let mut weight=0.;
 for row in accepted.into_values().filter(Value::is_object){
   let mut component=0.;let mut count=0u64;let mut measures=0u64;
   for r in row["actualCurrentNativeContextMeasures"].as_array().into_iter().flatten(){
      let (Some(gain),Some(n))=(r["actualExactContextConditionalGain"].as_f64().filter(|v|v.is_finite()),r["actualOriginalScoredTargets"].as_u64().filter(|v|*v>0))else{continue;};
      component+=gain/(1.+gain.abs());count=count.max(n);measures+=1;
   }
   if measures==0{continue;}
   let strength=count as f64/(count as f64+8.);
   // Modes on the same weights and current tokens are correlated, not
   // independent evidence. Conflicting modes dampen the proposal.
   total+=strength*component/measures as f64;weight+=strength;
   observations.push(row);
 }
 if observations.is_empty(){return Value::Null;}
 let preference=if weight>0.{1.+0.25*total/(weight+1.)}else{1.};
 json!({"schema":"asterion.control.current-native-context-association-strategy/1","actualCurrentOriginalTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),
   "actualReopenedIndependentNumericalContextAssociations":observations,"actualExactPriorSourceContextRevalidated":true,
   "actualMarginalRetainedContextStrategyPreference":preference,"actualAssociationDoesNotChooseMeaningOrAuthorizeExecution":true,"externalEffectsAuthorized":false})
}
pub(super) fn retained(s:&Interaction)->Result<Option<MeaningGraph>,String>{
 let row=&s.discourse[CONTEXT];if !valid(row,RETAINED_SCHEMA)||!record_scope_current(s,row){return Ok(None);}let graph:MeaningGraph=decode(&row["graph"],"retained native semantic meaning context")?;graph.validate()?;Ok(Some(graph))
}
/// Reconstruct only the exact previously observed semantic graph for a
/// conditional interrupted-source interpretation. Subsequent owner turns
/// are not silently substituted as the earlier referent context. A lost
/// source, different graph digest or revised proof leaves this unavailable.
pub(super) fn project_interrupted_original_context(s:&Interaction,pin:&Value,memory:u64)->Result<Option<(Value,BTreeSet<String>)>,String>{
 let Some(lease)=ephemeral_elysium_context(s)else{return Ok(None);};let Some(generation)=s.evidence.source_packet_generation()else{return Ok(None);};
 if pin["schema"]!="asterion.control.elysium-original-interrupted-context-pin/1"||pin["actualOriginalSourcePacketLease"]!=lease||pin["actualOriginalSourcePacketGeneration"].as_u64().is_none_or(|v|v==0||v>generation)||pin["actualPriorContextOnlyNotSelectedMeaning"]!=true||pin["externalEffectsAuthorized"]!=false{return Ok(None);}
 if serialized_extent(&s.discourse[CONTEXT])?.saturating_mul(8)>memory/3{return Ok(None);}
 let Some(graph)=retained(s)?else{return Ok(None);};let roots=pin["actualOriginalGraphSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 if roots.is_empty()||roots.iter().any(|r|!evidence::packet_source_allowed(lease,generation,r)){return Ok(None);}
 let available=graph.sources.values().map(|p|p.root.clone()).collect::<BTreeSet<_>>();if !roots.is_subset(&available){return Ok(None);}
 let removed=available.difference(&roots).cloned().collect::<BTreeSet<_>>();let graph=if removed.is_empty(){graph}else{graph.surviving(&removed)?};
 let value=serde_json::to_value(&graph).map_err(|e|e.to_string())?;
 if pin["actualOriginalNativeGraphSha256"]!=exact_context_graph_hash(&value)?{return Ok(None);}
 let prior_proof_roots=pin["actualOriginalGraphProofSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 let actual_proof_roots=graph.expressions.values().flat_map(|node|node.proof_references.iter().flat_map(|r|r.source_roots.iter().cloned())).collect::<BTreeSet<_>>();
 if actual_proof_roots!=prior_proof_roots||actual_proof_roots.iter().any(|r|!evidence::packet_source_allowed(lease,generation,r)||!available.contains(r)&&!s.evidence.roots().any(|v|v==r)){return Ok(None);}
 let last=pin["actualOriginalContextLastSemanticTurnPosition"].as_u64().filter(|v|*v>0);if last!=graph.alternatives.iter().map(|a|a.turn_position).max(){return Ok(None);}
 let row=seal_context(s,json!({"schema":RETAINED_SCHEMA,"graph":value,"lastOriginalOwnerSource":pin["actualOriginalContextLastOwnerSource"],"lastSemanticTurnPosition":last,"actualKnowledgeRevisionAtObservation":pin["actualOriginalContextKnowledgeRevision"],"actualOriginalInterruptedContextProjection":true,"externalEffectsAuthorized":false}))?;
 let mut access=roots;access.extend(actual_proof_roots);Ok(Some((row,access)))
}
fn link_owner_definition_revision(s:&Interaction,g:&mut MeaningGraph)->Result<(),String>{
 let record=&s.meaning["ownerLexicalMeaning"];if !dialogue::validated_owner_definition(s,record){return Ok(());}
 let (Some(old),Some(new),Some(predicate))=(record["supersededOwnerLexicalSource"].as_str(),record["originalSource"].as_str(),record["semanticPredicate"].as_str())else{return Ok(());};if old==new{return Ok(());}
 let mut endpoints=Vec::new();for (id,node) in &g.expressions{let Expression::RoleEquivalence{original,..}=&node.expression else{continue;};let Some(source)=node.scope.original_source.as_deref()else{continue;};if source!=old&&source!=new{continue;}let Some(original)=g.expressions.get(original)else{continue;};let Expression::Atom{atom,..}=&original.expression else{continue;};if atom.predicate==predicate{endpoints.push((source.to_owned(),id.clone(),node.source_pins.clone()));}}
 let previous=endpoints.iter().filter(|(source,_,_)|source==old).collect::<Vec<_>>();let current=endpoints.iter().filter(|(source,_,_)|source==new).collect::<Vec<_>>();
 if let ([(_,from,from_pins)],[(_,to,to_pins)])=(current.as_slice(),previous.as_slice()){let pins=from_pins.union(to_pins).cloned().collect();g.link(from,to,ContextLinkKind::ExplicitCorrection,pins)?;}
 Ok(())
}
/// Keep the actual fragment role and inherited graph expression as a
/// first-class source-qualified contextual dependency. This does not turn
/// an action/observational template or unresolved alternative into truth.
fn link_native_context_template(s:&Interaction,g:&mut MeaningGraph,current_roots:&BTreeSet<String>)->Result<(),String>{
 let selected=&s.meaning["actualSourceContextTemplate"];let alternatives=&s.meaning["actualOriginalContextRoleAlternatives"];if selected["schema"]!="asterion.control.exact-contextual-meaning-template/1"&&!alternatives.is_array(){return Ok(());}
 let owner_roots=current_roots.iter().filter_map(|root|{let row=g.expressions.get(root)?;if !matches!(row.expression,Expression::Speech{..}|Expression::Unresolved{..}){return None;}let owner=row.source_pins.iter().find(|p|g.sources.get(*p).is_some_and(|pin|pin.modality==Modality::OwnerUtterance&&pin.root==s.source))?;Some((root.clone(),owner.clone(),row.scope.clone()))}).collect::<Vec<_>>();if owner_roots.is_empty(){return Ok(());}
 let selected_dependency=if selected["schema"]=="asterion.control.exact-contextual-meaning-template/1"{dialogue::contextual_template_dependencies(s,g)?}else{None};
 let mut candidates=vec![];if let Some((prior,pins))=selected_dependency{candidates.push((prior,pins,selected["actualSelectedRoleProjection"].clone(),selected["actualOriginalFragment"].clone(),true));}
 else{for row in alternatives.as_array().into_iter().flatten(){let candidate=&row["candidate"];let projection=&candidate["projection"];let Some(prior)=candidate["prior"]["expression"].as_str().filter(|id|g.expressions.contains_key(*id))else{continue;};let pins=projection["source_pins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if pins.is_empty()||pins.iter().any(|id|!g.sources.contains_key(id)){continue;}candidates.push((prior.into(),pins,projection.clone(),candidate["fragment"].clone(),false));}}
 for (prior,prior_pins,projection,fragment,admitted) in candidates{let Some(fragment_source)=fragment["actualOriginalFragmentSource"].as_str()else{continue;};let Some(fragment_sha)=fragment["actualOriginalFragmentSha256"].as_str()else{continue;};let Some(span)=decode::<[u64;2]>(&fragment["actualOriginalFragmentAbsoluteSpan"],"exact contextual fragment source span").ok()else{continue;};
  let Some(fragment_pin)=g.sources.iter().find_map(|(id,p)| (p.root==fragment_source&&p.modality==Modality::OwnerUtterance&&p.original_byte_span==Some(span)&&p.sha256.as_deref()==Some(fragment_sha)).then_some(id.clone()))else{if admitted{return Err("E_SOURCE: actual contextual fragment source not retained".into());}continue;};
  let lang=fragment["actualOriginalLanguage"].as_str().unwrap_or(&s.language);let binder=digest("control.meaning.contextual-template-role",&json!([prior,projection["slot_identity"],fragment_sha]))?;let fragment_scope=scope(s,ScopeMode::SourceAttributed,fragment_source,&binder,lang,s.time)?;
  let replacement=&projection["replacement"];let value=replacement["value"].clone();let kind=match replacement["role_type"].as_str(){Some("entity")=>TermKind::Entity{canonical:value},Some("variable")=>TermKind::Variable{name:value["var"].as_str().unwrap_or("context_answer").into(),binder:binder.clone()},Some("concept")=>TermKind::Concept{namespace:format!("{lang}:source-contextual-lexeme"),identity:digest("control.meaning.source-contextual-lexeme",&replacement["lexical_identity"])?},_=>TermKind::Literal{value:replacement["scoped_operand"].as_object().map(|_|replacement["scoped_operand"].clone()).unwrap_or(value)}};
  let term=g.add_term(&fragment_scope,kind)?;let local=fragment["actualOriginalFragmentOperandWitness"]["actualOriginalRoleSourceSpan"].as_array().and_then(|v|v.first()?.as_u64().zip(v.get(1)?.as_u64())).and_then(|(a,b)|span[0].checked_add(a).zip(span[0].checked_add(b))).filter(|(a,b)|a<b&&*b<=span[1]).map(|(a,b)|[a,b]);let mut roles=Vec::new();for change in projection["exact_role_changes"].as_array().into_iter().flatten(){let Some(role)=change["actualOriginalRoleOccurrence"]["role"].as_str()else{continue;};roles.push(SourceRole{role:role.into(),term:term.clone(),original_span:local,span_coordinate:"exact-absolute-original-fragment-byte-span".into()});}
  if roles.is_empty(){continue;}let mut pins=prior_pins.clone();pins.insert(fragment_pin.clone());let qualifier=if admitted{Qualification::SourceAttributed}else{Qualification::CompetingInterpretation};let role_expression=g.add_expression(&fragment_scope,Expression::SourceRole{predicate:"native-contextual-role-template".into(),roles,original_scope_digest:binder},qualifier,pins.clone())?;g.link(&role_expression,&prior,ContextLinkKind::SourceDependency,pins.clone())?;
  for(root,owner,_)in &owner_roots{let mut all=pins.clone();all.insert(owner.clone());if admitted{g.require_source_dependencies(root,&all)?;g.link(root,&prior,ContextLinkKind::SourceDependency,all.clone())?;g.link(root,&role_expression,ContextLinkKind::SourceDependency,all)?;}else{g.link(root,&role_expression,ContextLinkKind::SupportingEvidence,all)?;}}
 }
 Ok(())
}
/// Retain the explicit owner correction as an actual common graph relation
/// to the prior question, qualified by both original owner utterances and
/// the exact observed clarification. It is not a correction of a world fact.
fn link_native_acoustic_correction(s:&Interaction,g:&mut MeaningGraph,current_roots:&BTreeSet<String>)->Result<(),String>{
 if !s.meaning["actualNativeAcousticCorrection"].is_object(){return Ok(());}
 let (prior,original_pins)=super::live_ordinary_voice_source::validated_displayed_correction(s,g)?.ok_or("E_SOURCE: exact original displayed acoustic clarification withdrawn")?;
 let mut dependencies=original_pins.into_iter().map(|p|g.add_source(p)).collect::<Result<BTreeSet<_>,_>>()?;
 let owner_roots=current_roots.iter().filter_map(|root|{let row=g.expressions.get(root)?;if !matches!(row.expression,Expression::Speech{..}){return None;}let pin=row.source_pins.iter().find(|p|g.sources.get(*p).is_some_and(|p|p.modality==Modality::OwnerUtterance&&p.root==s.source))?;Some((root.clone(),pin.clone()))}).collect::<Vec<_>>();
 if owner_roots.is_empty(){return Err("E_SOURCE: explicit current owner selected acoustic question not retained".into());}
 for(root,owner)in owner_roots{dependencies.insert(owner);g.require_source_dependencies(&root,&dependencies)?;g.link(&root,&prior,ContextLinkKind::ExplicitCorrection,dependencies.clone())?;}
 Ok(())
}
fn next_context(s:&Interaction,current:MeaningGraph)->Result<(MeaningGraph,Vec<Value>,BTreeSet<String>),String>{
 let mut graph=retained(s)?.unwrap_or_default();let mut current_roots=current.alternatives.iter().map(|r|r.expression.clone()).collect::<BTreeSet<_>>();
 let evicted=graph.merge_resource_scoped(&current,graph_budget(s).saturating_sub(4096))?;match link_native_context_template(s,&mut graph,&current_roots){Ok(())=>{},Err(e)if e.starts_with("E_SOURCE")&&!evicted.is_empty()&&s.meaning["actualSourceContextTemplate"]["schema"]=="asterion.control.exact-contextual-meaning-template/1"=>return Err("E_RESOURCE: inherited contextual source dependency could not be retained within the current meaning graph grant".into()),Err(e)=>return Err(e)}match link_native_acoustic_correction(s,&mut graph,&current_roots){Ok(())=>{},Err(e)if e.starts_with("E_SOURCE")&&!evicted.is_empty()=>return Err("E_RESOURCE: original displayed acoustic clarification dependency could not be retained within the current meaning graph grant".into()),Err(e)=>return Err(e)}match link_owner_definition_revision(s,&mut graph){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e)}current_roots.extend(s.discourse[CONTEXT]["optionalAdjacencyDeferredRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|graph.expressions.contains_key(*v)).map(str::to_owned));let deferred=graph.relate_current(&current_roots)?;graph.validate()?;Ok((graph,evicted,deferred))
}
/// Terminal acquisition includes actual native answer proof, original
/// document semantic receipts and exact measured/perceptual source terms.
/// No observer recomputes the original parse or proof; missing semantics
/// remain original scope alternatives.
pub(super) fn observe(s:&mut Interaction,grant:&Value,c:&AtomicBool){
 if !matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action")||!contextual_owner_source(s,&s.source){return;}
 let rule_cursor=&s.answers["actualNativeUnifiedVisualScene"]["actualCanonicalMeaningGraphProof"]["actualNativeSourceRuleRetentionCursor"];
 if registered_utterance(&s.source)&&!c.load(Ordering::Acquire)&&valid(rule_cursor,"asterion.control.source-rule-bank-observation/1")&&rule_cursor["originalSource"]==s.source&&rule_cursor["originalUtteranceSha256"]==hash(&s.text)&&rule_cursor["previousBankDigest"]==s.discourse[SOURCE_RULE_BANK]["digest"]&&rule_cursor["externalEffectsAuthorized"]==false&&MeaningGraph::validate_source_rule_bank(&rule_cursor["bank"]).is_ok()&&serialized_extent(&rule_cursor["bank"]).is_ok_and(|bytes|bytes.saturating_mul(2)<=graph_budget(s)/4){
  s.discourse[SOURCE_RULE_BANK]=rule_cursor["bank"].clone();
 }
 let result=(||->Result<Option<Value>,String>{
  if c.load(Ordering::Acquire){return Ok(None);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
  let (mut current,roots)=match current(s)?{Some(v)=>v,None=>{let pending=&s.discourse["nativeMeaningResourceDeferred"];if pending["originalSource"]==s.source&&pending["serializedGraphGrant"].as_u64().unwrap_or(0)>=graph_budget(s){return Err("E_RESOURCE: original semantic cohort retained for larger graph grant".into());}build_current(s)?}};
  if current.alternatives.is_empty(){return Ok(None);}let owner=current.add_source(owner_pin(s,original_span(s)))?;let mut deferred_modalities=Vec::<String>::new();
  if s.answers["actualContextualProofQueryScopes"].is_array(){let before=current.clone();match add_actual_proofs(s,&mut current,&roots,&owner){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>{deferred_modalities.push(e);if current.validate().is_err(){current=before;}},Err(e)=>return Err(e)}}else{add_actual_proofs(s,&mut current,&roots,&owner)?;}
  if s.answers["actualNativeExactAlgebraProof"].is_object(){let before=current.clone();match add_formal_proof(s,&mut current,&roots,&owner){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>current=before.clone(),Err(e)=>return Err(e)}if !serialized_extent(&current).is_ok_and(|n|n<=graph_budget(s)&&n.saturating_mul(8)<=memory){current=before;}}
  if s.answers["actualReviewedArtifactMeaning"].is_object(){let before=current.clone();match super::binary_meaning::retain_source_answer(s,&mut current,&roots){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>current=before.clone(),Err(e)=>return Err(e)}if !serialized_extent(&current).is_ok_and(|n|n<=graph_budget(s)&&n.saturating_mul(8)<=memory){current=before;}}
  // Each source kind is independently bounded. A large optional modality
  // cannot erase a complete current admitted language interpretation.
  for acquire in [add_documents as fn(&Interaction,&mut MeaningGraph,&str)->Result<(),String>,add_visual,add_engineering]{
   let budget=graph_budget(s).min(memory/8);
   let remaining=budget.saturating_sub(current.admitted_extent()?);
   let mut modality=MeaningGraph::default();modality.set_resource_budget(remaining)?;
   let modality_owner=match modality.add_source(owner_pin(s,original_span(s))){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{deferred_modalities.push(e);continue;},Err(e)=>return Err(e)};
   match acquire(s,&mut modality,&modality_owner){
    Ok(())=>{},
    Err(e)if e.starts_with("E_RESOURCE")=>{deferred_modalities.push(e);if modality.validate().is_err(){continue;}},
    Err(e)=>return Err(e)
   }
   if modality.alternatives.is_empty(){continue;}
   match current.merge_preserving(modality,budget){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>deferred_modalities.push(e),Err(e)=>return Err(e)}
  }
  let(graph,evicted,deferred)=next_context(s,current)?;let mut pending=s.discourse[CONTEXT]["activeContextDeferredSources"].as_array().cloned().unwrap_or_default();for row in evicted{if !pending.contains(&row){pending.push(row);}}
  let live_roots=graph.sources.values().map(|p|p.root.as_str()).collect::<BTreeSet<_>>();pending.retain(|r|!r["originalSource"]["root"].as_str().is_some_and(|x|live_roots.contains(x)));
  let deferred_turns=pending.iter().filter_map(|r|r["turnPosition"].as_u64()).collect::<BTreeSet<_>>();
  let record=seal_context(s,json!({"schema":RETAINED_SCHEMA,"graph":graph,"activeContextDeferredTurnPositions":deferred_turns,"activeContextDeferredSources":pending,"optionalAdjacencyDeferred":deferred.len(),"optionalAdjacencyDeferredRoots":deferred,"optionalSourceAcquisitionDeferred":deferred_modalities,"renewableResourceBudget":true,"lastOriginalOwnerSource":s.source,"lastSemanticTurnPosition":semantic_position(s),"actualKnowledgeRevisionAtObservation":s.knowledge.revision,"externalEffectsAuthorized":false}))?;
  if !serialized_extent(&record).is_ok_and(|n|n<=graph_budget(s)&&n.saturating_mul(8)<=memory){return Ok(None);}
  Ok(Some(record))
 })();
 match result{Ok(Some(record))=>{let graph=&record["graph"];if s.answers.is_object(){s.answers["nativeMeaningContextReceipt"]=json!({"actualRetainedMeaningGraphDigest":record["digest"],"actualTermCount":graph["terms"].as_object().map_or(0,|v|v.len()),"actualScopedExpressionCount":graph["expressions"].as_object().map_or(0,|v|v.len()),"actualOriginalAlternativeCount":graph["alternatives"].as_array().map_or(0,Vec::len),"activeContextDeferredTurnPositions":record["activeContextDeferredTurnPositions"],"optionalAdjacencyDeferred":record["optionalAdjacencyDeferred"],"optionalSourceAcquisitionDeferred":record["optionalSourceAcquisitionDeferred"],"nativeProofEnginePreserved":true,"externalEffectsAuthorized":false});}s.discourse[CONTEXT]=record;},Ok(None)=>{},Err(detail)=>{if s.answers.is_object(){s.answers["nativeMeaningContextAdmissionGap"]=json!({"detail":detail,"ordinaryNativeAnswerPreserved":true});}}}
 if registered_utterance(&s.source){let _=super::goal_learning_profile::retain_current_accepted_meaning(s);}
 if let Some(o)=s.discourse.as_object_mut(){o.remove(CURRENT);}
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut out=BTreeSet::new();for field in [CONTEXT,CURRENT]{let row=&s.discourse[field];if !record_scope_current(s,row){continue;}out.extend(s.discourse[field]["activeContextDeferredSources"].as_array().into_iter().flatten().filter_map(|v|v["originalSource"]["root"].as_str().map(str::to_owned)));let graph=&s.discourse[field]["graph"];out.extend(graph["sources"].as_object().into_iter().flatten().filter_map(|(_,p)|p["root"].as_str().map(str::to_owned)));for (_,node) in graph["expressions"].as_object().into_iter().flatten(){out.extend(node["proofReferences"].as_array().into_iter().flatten().flat_map(|r|r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)));}}out}
fn surviving_graph(s:&Interaction,removed:&BTreeSet<String>)->Value{let Some(graph)=retained(s).ok().flatten()else{return Value::Null;};let Ok(graph)=graph.surviving(removed)else{return Value::Null;};if graph.alternatives.is_empty(){return Value::Null;}let deferred=s.discourse[CONTEXT]["activeContextDeferredSources"].as_array().into_iter().flatten().filter(|r|!r["originalSource"]["root"].as_str().is_some_and(|v|removed.contains(v))).cloned().collect::<Vec<_>>();let position=graph.alternatives.iter().map(|a|a.turn_position).max().unwrap_or(0);let source=graph.alternatives.iter().filter(|a|a.turn_position==position).filter_map(|a|graph.sources.get(&a.original_source_pin)).find(|p|p.modality==Modality::OwnerUtterance).map(|p|p.root.clone());seal_context(s,json!({"schema":RETAINED_SCHEMA,"graph":graph,"lastOriginalOwnerSource":source,"lastSemanticTurnPosition":position,"actualKnowledgeRevisionAtObservation":s.knowledge.revision,"originalSourceRetractionApplied":true,"activeContextDeferredSources":deferred,"externalEffectsAuthorized":false})).unwrap_or_default()}

pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let graph=surviving_graph(s,removed);
 let bank=MeaningGraph::surviving_source_rule_bank(&s.discourse[SOURCE_RULE_BANK],removed).unwrap_or(Value::Null);
 json!({"graph":graph,"sourceRuleBank":bank})
}
pub(super) fn restore_surviving(s:&mut Interaction,value:Value){
 if value["graph"].is_object(){s.discourse[CONTEXT]=value["graph"].clone();}
 if value["sourceRuleBank"].is_object()&&MeaningGraph::validate_source_rule_bank(&value["sourceRuleBank"]).is_ok(){s.discourse[SOURCE_RULE_BANK]=value["sourceRuleBank"].clone();}
}
/// Independently admitted complete alternative reads use the same graph
/// compiler before entering native proof. The caller has already checked
/// full original surface/role admission; the graph won't widen scope.
pub(super) fn alternative_query(s:&Interaction,m:&Value)->Result<Option<(Vec<Atom>,query::Projection,Option<Value>)>,String>{
 let mut graph=graph_for(s)?;let pin=graph.add_source(owner_pin(s,original_span(s)))?;
 let sc=scope(s,ScopeMode::NativeContext,&s.source,&digest("control.meaning.independent-query-binding",m)?,&s.language,s.time)?;
 let roots=meaning_roots(s,&mut graph,m,&sc,&pin,0)?;let [root]=roots.as_slice()else{return Ok(None);};let Some((force,atoms))=graph.exact_native_query(root)else{return Ok(None);};
 let projection=match force{SpeechForce::Count=>query::Projection::DistinctCount,SpeechForce::Alternative=>query::Projection::GroundedAlternatives,_=>query::Projection::Bindings};
 let original=actual_atoms(&m["atoms"]);if original.as_ref()!=Some(&atoms){return Err("E_INTEGRITY: independent canonical query changed original atoms".into());}
 let excluded=graph.expressions.get(root).and_then(|n|if let Expression::Speech{content,..}=&n.expression{graph.expressions.get(content)}else{None}).and_then(|n|if let Expression::QueryScope{excluded_binding,..}=&n.expression{excluded_binding.clone()}else{None});
 if excluded.as_ref()!=m.get("excludedBinding").filter(|v|!v.is_null()){return Err("E_INTEGRITY: independent canonical query changed original exclusions".into());}
 Ok(Some((atoms,projection,excluded)))
}
pub(super) fn typed_query(s:&Interaction,m:&Value)->Result<Option<(Vec<Atom>,Vec<Value>)>,String>{
 let mut graph=graph_for(s)?;let pin=graph.add_source(owner_pin(s,original_span(s)))?;let sc=scope(s,ScopeMode::NativeContext,&s.source,&digest("control.meaning.independent-typed-query-binding",m)?,&s.language,s.time)?;
 let roots=meaning_roots(s,&mut graph,m,&sc,&pin,0)?;let [root]=roots.as_slice()else{return Ok(None);};let Some(n)=graph.expressions.get(root)else{return Ok(None);};let Expression::Speech{content,..}=&n.expression else{return Ok(None);};let Some(n)=graph.expressions.get(content)else{return Ok(None);};
 let Expression::QueryScope{content,class_constraints,..}=&n.expression else{return Ok(None);};let Some(atoms)=graph.native_atoms(content)else{return Ok(None);};if class_constraints.is_empty(){return Ok(None);}
 let constraints=class_constraints.iter().map(|c|c.original_descriptor.clone()).collect::<Vec<_>>();
 if actual_atoms(&m["atoms"]).as_ref()!=Some(&atoms){return Err("E_INTEGRITY: typed canonical query changed original joined atoms".into());}Ok(Some((atoms,constraints)))
}
/// Exact retained typed answer/proof groups are a shared input to entity
/// and proposition reference resolution. Source attribution and original
/// time survive even if later evidence changes; the new question rechecks
/// the actual live belief rather than repeating the historical answer.
pub(super) fn proposition_groups(s:&Interaction)->Vec<Value>{let Some(graph)=retained(s).ok().flatten()else{return vec![];};proposition_groups_from_graph(s,&graph)}
pub(super) fn proposition_groups_from_graph(s:&Interaction,graph:&MeaningGraph)->Vec<Value>{
 let mut rows=vec![];
 let mut alternatives=graph.alternatives.iter().filter(|a|graph.sources.get(&a.original_source_pin).is_some_and(|p|p.modality==Modality::OwnerUtterance)).collect::<Vec<_>>();alternatives.sort_by_key(|a|std::cmp::Reverse(a.turn_position));
 for alternative in alternatives{
  let Some(pin)=graph.sources.get(&alternative.original_source_pin)else{continue;};let Some([a,b])=pin.original_byte_span else{continue;};
  if pin.root==s.source&&b>s.source_text_origin_offset{continue;}
  let Some(root)=graph.expressions.get(&alternative.expression)else{continue;};if root.scope.mode!=ScopeMode::NativeContext||root.scope.project_identity!=project_identity(s){continue;}
  let Expression::Speech{original_act,content,..}=&root.expression else{continue;};let typed_scope=graph.expressions.get(content).and_then(|n|if let Expression::QueryScope{class_constraints,..}=&n.expression{Some(json!(class_constraints.iter().map(|r|&r.original_descriptor).collect::<Vec<_>>()))}else{None}).unwrap_or_default();
  // Every joined answer is its own actual binding group. No union of
  // separate solution tuples is treated as one conjunction.
  for link in graph.context_links.iter().filter(|l|l.from==alternative.expression&&l.kind==ContextLinkKind::DerivedFrom){
   let Some(answer)=graph.expressions.get(&link.to)else{continue;};let Expression::Answer{content,bindings,..}=&answer.expression else{continue;};
   let mut pending=vec![content.as_str()];let mut claims=vec![];let mut seen=BTreeSet::new();
   while let Some(id)=pending.pop(){if !seen.insert(id.to_owned()){continue;}let Some(node)=graph.expressions.get(id)else{continue;};
    if let Expression::Atom{atom,..}=&node.expression{if atom.predicate.starts_with("event_"){continue;}for proof in &node.proof_references{
      if claims.iter().any(|r:&Value|r["atom"]==json!(atom)){continue;}claims.push(json!({"atom":atom,"originalBeliefId":proof.belief_id,"sourceRoots":proof.source_roots,"actualOriginalEpistemicScope":proof.epistemic}));
    }}else{pending.extend(node.expression.children());}
   }
   if claims.is_empty(){continue;}
   rows.push(json!({"actualOriginalSource":pin.root,"actualOriginalSourceSpan":[a,b],"actualOriginalAct":original_act,"actualOriginalAnswerBindings":bindings,"originalQuestionTime":answer.scope.time,"actualGroundedPropositions":claims,"actualOriginalTypedScope":typed_scope,"originalSourceScopeNotExpanded":true,"sourceAttributionNotWorldTruth":true,"actualTypedMeaningProofGroupIdentity":link.to,"actualNativeSemanticTurnPosition":alternative.turn_position}));

  }
 }
 rows
}
pub(super) fn proposition_group_available(s:&Interaction,group:&Value)->bool{proposition_groups(s).contains(group)}
pub(super) fn source_order(s:&Interaction)->Vec<String>{let Some(graph)=retained(s).ok().flatten()else{return vec![];};source_order_from_graph(&graph)}
pub(super) fn source_order_from_graph(graph:&MeaningGraph)->Vec<String>{let mut rows=graph.alternatives.iter().filter_map(|a|{let p=graph.sources.get(&a.original_source_pin)?;(p.modality==Modality::OwnerUtterance).then_some((a.turn_position,p.root.clone()))}).collect::<Vec<_>>();rows.sort_by_key(|(i,_)|std::cmp::Reverse(*i));let mut seen=BTreeSet::new();rows.into_iter().filter_map(|(_,r)|if seen.insert(r.clone()){Some(r)}else{None}).collect()}
pub(super) fn accepted_hypothetical(s:&mut Interaction)->Result<Option<Value>,String>{
 let Some((g,roots))=ensure_current(s)?else{return Ok(None);};let [root]=roots.as_slice()else{return Ok(None);};let Some(n)=g.expressions.get(root)else{return Ok(None);};let Expression::Speech{content,..}=&n.expression else{return Ok(None);};let Some(n)=g.expressions.get(content)else{return Ok(None);};
 let Expression::Hypothetical{assumptions,retract,query,replace_opposites,query_excluded,..}=&n.expression else{return Ok(None);};
 let a=if let Some(id)=assumptions{let Some(v)=g.exact_atoms(id)else{return Ok(None);};v}else{vec![]};let r=if let Some(id)=retract{let Some(v)=g.exact_atoms(id)else{return Ok(None);};v}else{vec![]};let Some(target)=g.exact_atoms(query)else{return Ok(None);};
 if json!(a)!=s.meaning.get("assumptions").cloned().unwrap_or(json!([]))||json!(r)!=s.meaning.get("retract").cloned().unwrap_or(json!([]))||actual_atoms(&s.meaning["atoms"]).as_ref()!=Some(&target)||*replace_opposites!=(s.meaning["replaceOpposites"]==true)||query_excluded.as_ref()!=s.meaning.get("queryExcluded").filter(|v|!v.is_null()){return Err("E_INTEGRITY: canonical hypothetical changed explicit branch scope".into());}
 Ok(Some(json!({"query":target,"assumptions":a,"retract":r,"replaceOpposites":replace_opposites,"queryExcluded":query_excluded})))
}
pub(super) fn accepted_quantifier_readings(s:&mut Interaction)->Result<Option<Value>,String>{
 let Some((g,roots))=ensure_current(s)?else{return Ok(None);};let Some(original)=s.meaning["readings"].as_array()else{return Ok(None);};if roots.len()!=original.len(){return Ok(None);}
 let mut readings=vec![];for (root,row)in roots.iter().zip(original){
  let Some(n)=g.expressions.get(root)else{return Ok(None);};let Expression::Speech{content,..}=&n.expression else{return Ok(None);};let Some(n)=g.expressions.get(content)else{return Ok(None);};
  let Expression::Quantified{operator,binder,restriction,conclusion,outer_negative}=&n.expression else{return Ok(None);};
  let Some(term)=g.terms.get(binder)else{return Ok(None);};let TermKind::Variable{name,..}=&term.term else{return Ok(None);};
  let Some(premises)=g.exact_atoms(restriction)else{return Ok(None);};let Some(head)=g.exact_atoms(conclusion)else{return Ok(None);};let [head]=head.as_slice()else{return Ok(None);};
  if row["quantifier"]!=operator.as_str()||row["quantifierScope"]["boundVariable"]["var"]!=name.as_str()||row["premises"]!=json!(premises)||row["conclusion"]!=json!(head)||*outer_negative!=(row["quantifierScope"]["quantifierOperatorNegated"]==true){return Err("E_INTEGRITY: canonical quantified scope changed original restriction".into());}
  let mut r=row.clone();r["premises"]=json!(premises);r["conclusion"]=json!(head);r["quantifierScope"]["boundVariable"]=json!({"var":name});readings.push(r);
 }
 Ok(Some(json!(readings)))
}
fn purely_ground(r:&ProofRequest)->bool{match r{ProofRequest::Ground(a)=>!a.predicate.starts_with("event_"),ProofRequest::All(v)|ProofRequest::Any(v)=>!v.is_empty()&&v.iter().all(purely_ground),ProofRequest::Not(v)=>purely_ground(v),_=>false}}
fn composed_proof_surface(v:&Value)->Value{
 if let Some(atom)=v.get("requestedAtom"){return json!({"kind":"ground","status":v["status"],"proofs":[{"atom":atom,"status":v["status"],"actualCurrentProof":v["actualNativeProof"],"actualHypotheticalDerivation":[]}]});}
 if matches!(v["kind"].as_str(),Some("all"|"any")){return json!({"kind":v["kind"],"status":v["status"],"children":v["actualIndependentScopedProofs"].as_array().into_iter().flatten().map(composed_proof_surface).collect::<Vec<_>>(),"actualCanonicalMeaningProof":true});}
 if v["actualNegatedScopeProof"].is_object(){return json!({"kind":"not","status":v["status"],"child":composed_proof_surface(&v["actualNegatedScopeProof"]),"actualCanonicalMeaningProof":true});}v.clone()
}
/// The composed ordinary clause engine uses this shared canonical proof
/// carrier for all admitted ground Boolean scopes; its existing richer
/// hypothetical/quantifier/event mechanisms remain the scoped fallback.
pub(super) fn composed_ground_proof(s:&Interaction,original:&Value,checkpoint:Option<&Value>,work:&mut u64,c:&AtomicBool)->Result<Option<(TruthSupport,Value,Option<Value>)>,String>{
 if *work==0{return Ok(None);}let mut g=graph_for(s)?;let pin=g.add_source(owner_pin(s,original_span(s)))?;
 let sc=scope(s,ScopeMode::NativeContext,&s.source,&digest("control.meaning.composed-current-binding",original)?,&s.language,s.time)?;
 let Some(root)=composed(&mut g,&sc,original,&pin,Qualification::NativeAdmittedMeaning,0)?else{return Ok(None);};
 if let Some(result)=g.evaluate_ground_dag(&root,&s.knowledge,s.time,checkpoint,work,c)?{return Ok(Some(result));}
 Ok(None)
}

/// Revalidate retained original document spans against the currently
/// selected source bytes before they can qualify a transferable rule.
/// Original source permissions are never inferred from the context cache.
fn current_rule_source_pin(pin:&SourcePin,docs:&mut VisualArtifactIndex<'_>,facts:&mut VisualProofIndex<'_>)->bool{
 if pin.modality==Modality::OriginalDocument{
  let(Some(sha),Some(scope),Some(span),Some(receipt))=(&pin.sha256,&pin.scope_digest,pin.original_byte_span,&pin.receipt_digest)else{return false;};
  return docs.valid(&json!({"authority":"selectedArtifactSpan","sourceRoot":pin.root,"sourceArtifactSha256":sha,"sourceSelectedScopeDigest":scope,"sourceByteSpan":span,"sourceByteSpanDigest":receipt}));
 }
 if pin.modality==Modality::NativeKnowledge{
  let(Some(scope),Some(receipt))=(&pin.scope_digest,&pin.receipt_digest)else{return false;};
  for fact in facts.for_root(&pin.root){let reference=json!({"authority":"originalFact","sourceRoot":pin.root,"sourceFactId":fact.id,"sourceFactDigest":receipt});if facts.valid(&reference)&&digest("control.meaning.exact-measured-source-fact",&reference).ok().as_ref()==Some(scope){return true;}}
 }
 false
}
fn contains_exact_media_identity(value:&Value,sha:&str)->bool{
 let mut pending=vec![value];while let Some(v)=pending.pop(){match v{Value::String(s)if s==sha=>return true,Value::Array(a)=>pending.extend(a),Value::Object(o)=>pending.extend(o.values()),_=>{}}}false
}
/// Source rule queries use the exact currently reviewed original
/// document/artifact sources and the same retained canonical graph as
/// the scene interpreter. No prior source root is admitted by history.
pub(super) fn ordinary_rule_query_graph(s:&Interaction,plan:Option<&Value>)->Result<(MeaningGraph,BTreeSet<String>),String>{ordinary_rule_query_graph_with_scene(s,plan,None)}
pub(super) fn ordinary_rule_query_graph_with_scene(s:&Interaction,plan:Option<&Value>,scene:Option<&Value>)->Result<(MeaningGraph,BTreeSet<String>),String>{
 let mut fresh=graph_for(s)?;
 let _=fresh.add_source(owner_pin(s,original_span(s)))?;
 if s.evidence.has_reviewed_static_artifact(){let _=super::binary_meaning::ingest(s,&mut fresh,&[],semantic_position(s))?;}
 // A document scoped answer may already hold current independently
 // acquired clauses. Revalidate exact original bytes before adding them.
 let owner=fresh.add_source(owner_pin(s,original_span(s)))?;if let Some(role)=plan{add_document_plan(s,&mut fresh,&owner,role)?;}else{add_documents(s,&mut fresh,&owner)?;}
 let mut available=fresh.sources.keys().cloned().collect::<BTreeSet<_>>();
 let mut graph=retained(s)?.unwrap_or_default();
 // A current directly observed scene can be consumed before terminal
 // retention, independently revalidating its exact source witnesses.
 {let before=fresh.clone();let result=if let Some(scene)=scene{let demand=VisualProofDemand::from_scene(scene);add_visual_scene(s,&mut fresh,scene,demand.as_ref()).map(|_|())}else{add_visual(s,&mut fresh,"")};if let Err(e)=result{if !e.starts_with("E_RESOURCE"){return Err(e);}fresh=before;}available.extend(fresh.sources.keys().cloned());}
 let mut docs=VisualArtifactIndex::new(s)?;let mut facts=VisualProofIndex::new(s);
 for(id,pin)in &graph.sources{if !available.contains(id)&&(current_rule_source_pin(pin,&mut docs,&mut facts)||super::dialogue::exact_retained_owner_source_pin(s,pin)){available.insert(id.clone());}}
 // Media observation pins carry a hash of the exact source reference
 // group, and each original Fact also receives its own current pin.
 // Revalidate the retained source group through a complete original
 // observed support set; a coincidentally named root is not sufficient.
 for node in graph.expressions.values(){
  for set in &node.source_support_sets{
   for id in set.iter().filter(|id|!available.contains(*id)).cloned().collect::<Vec<_>>(){let Some(pin)=graph.sources.get(&id)else{continue;};if !matches!(pin.modality,Modality::Image|Modality::Video|Modality::Audio){continue;}
    let counterparts=set.iter().filter(|k|graph.sources.get(*k).is_some_and(|p|p.root==pin.root&&p.modality==Modality::NativeKnowledge)).collect::<Vec<_>>();
    if counterparts.is_empty()||counterparts.iter().any(|k|!available.contains(*k)){continue;}
    // The sealed retained graph binds its source modality to exact
    // original measurement Fact digests validated above. Require the
    // original media identity in the exact current measurement record.
    let Some(sha)=pin.sha256.as_deref()else{continue;};
    let has_media=counterparts.iter().any(|k|graph.sources.get(*k).and_then(|p|p.receipt_digest.as_deref()).is_some_and(|receipt|facts.for_root(&pin.root).any(|fact|facts.valid(&json!({"authority":"originalFact","sourceRoot":pin.root,"sourceFactId":fact.id,"sourceFactDigest":receipt}))&&contains_exact_media_identity(&json!(fact.atom.arguments),sha))));
    if has_media{available.insert(id);}
   }
  }
 }
 if fresh.expressions.is_empty(){graph.set_resource_budget(graph_budget(s))?;let pin=graph.add_source(owner_pin(s,original_span(s)))?;available.insert(pin);}else{graph.merge_resource_scoped(&fresh,graph_budget(s))?;}
 available.retain(|id|graph.sources.contains_key(id));
 Ok((graph,available))
}
pub(super) fn original_rule_bank(s:&Interaction)->Value{s.discourse[SOURCE_RULE_BANK].clone()}
pub(super) fn remember_ordinary_rule_bank(s:&mut Interaction,bank:&Value)->Result<(),String>{
 if bank.is_object()&&bank["digest"]!=s.discourse[SOURCE_RULE_BANK]["digest"]&&MeaningGraph::validate_source_rule_bank(bank).is_ok()&&serialized_extent(bank)?.saturating_mul(2)<=graph_budget(s)/4{s.discourse[SOURCE_RULE_BANK]=bank.clone();}
 Ok(())
}
/// Independently learned cross-source rules may refine the interpretation
/// of a currently observed candidate, but cannot create new measurements.
fn scene_context_rule_inference(s:&Interaction,current:&MeaningGraph,roots:&BTreeSet<String>,pins:&BTreeSet<String>)->Result<(BTreeMap<String,Value>,Value),String>{
 let prior=&s.discourse[SOURCE_RULE_BANK];
 let mut queries=BTreeMap::<String,String>::new();
 for root in roots{let Some(node)=current.expressions.get(root)else{continue;};if !matches!(node.qualification,Qualification::CompetingInterpretation|Qualification::SourceAttributed){continue;}
  let atom=match &node.expression{Expression::Atom{..}=>Some(root.clone()),Expression::SourceObservation{content:Some(atom),..} if current.expressions.get(atom).is_some_and(|n|matches!(n.expression,Expression::Atom{..}))=>Some(atom.clone()),_=>None};if let Some(atom)=atom{queries.insert(root.clone(),atom);}
 }
 if queries.is_empty(){return Ok((BTreeMap::new(),prior.clone()));}
 let mut scope=match retained(s)?{Some(graph)=>graph,None=>current.clone()};let mut available=pins.clone();
 let mut docs=VisualArtifactIndex::new(s)?;let mut facts=VisualProofIndex::new(s);
 for (id,pin) in &scope.sources{if !available.contains(id)&&current_rule_source_pin(pin,&mut docs,&mut facts){available.insert(id.clone());}}
 // There must be a nontrivial independent source pool before allocation
 // of executable discovery work. This check is a necessary lower bound
 // on two fit and one validation source per signed outcome, not a score.
 let live_sources=scope.sources.iter().chain(current.sources.iter()).filter(|(id,pin)|available.contains(*id)&&pin.sha256.is_some()).map(|(_,pin)|pin.root.clone()).collect::<BTreeSet<_>>();
 if live_sources.len()<4{return Ok((BTreeMap::new(),prior.clone()));}
 match scope.merge_resource_scoped(current,graph_budget(s)){Ok(_)=>{},Err(e)if e.starts_with("E_RESOURCE")=>return Ok((BTreeMap::new(),prior.clone())),Err(e)=>return Err(e)}
 available.retain(|p|scope.sources.contains_key(p));let target=pins.intersection(&available).cloned().collect::<BTreeSet<_>>();
 let mut work=graph_budget(s)/128;let cancelled=AtomicBool::new(false);
 let requested=queries.values().cloned().collect::<BTreeSet<_>>();
 let(inferred,bank)=scope.infer_source_rules_retained(&requested,&available,&target,&s.knowledge,s.time,&mut work,&cancelled,prior,graph_budget(s)/4)?;
 Ok((queries.into_iter().filter_map(|(root,atom)|inferred.get(&atom).cloned().map(|proof|(root,proof))).collect(),bank))
}

/// The graph already binds exact obligation expression ordinals. Preserve
/// the exact original row identity through reconciliation, including
/// competing rows with the same span and operation kind.
fn original_visual_obligation_identity(row:&Value)->String{
 use sha2::{Digest,Sha256};
 struct Sink(Sha256);
 impl std::io::Write for Sink{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
 let mut sink=Sink(Sha256::new());if serde_json::to_writer(&mut sink,row).is_err(){return String::new();}format!("{:x}",sink.0.finalize())
}
pub(super) fn canonical_scene_proof(s:&Interaction,scene:&Value)->Result<Value,String>{
 let mut graph=graph_for(s)?;let demand=VisualProofDemand::from_scene(scene);let roots=add_visual_scene(s,&mut graph,scene,demand.as_ref())?;graph.validate()?;
 // Every admitted pin in this graph was just independently validated
 // against the current source Fact or selected artifact bytes.
 let pins=graph.sources.keys().cloned().collect::<BTreeSet<_>>();let wanted=scene["objectiveInterpretation"]["actualRelevantRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let proof_roots=wanted.iter().filter_map(|id|roots.get(*id)).chain(scene["objectiveInterpretation"]["actualRelevantSemanticHypothesisAssessments"].as_array().into_iter().flatten().filter_map(|row|row["actualSemanticHypothesisId"].as_str().or_else(||row["hypothesisId"].as_str())).filter_map(|id|roots.get(id))).chain(scene["objectiveInterpretation"]["actualExplicitSourceObligationAnswers"].as_array().into_iter().flatten().enumerate().filter_map(|(index,_)|roots.get(&format!("obligation:{index}")))).cloned().collect::<BTreeSet<_>>();
 let mut source_proofs=graph.source_qualified_proofs_with_live_knowledge(&proof_roots,&pins,&s.knowledge,s.time);
 // Request the source rules for the interpreted relations and every exact
 // premise of the original obligation, using only live selected sources.
 let mut rule_roots=proof_roots.clone();for proof in source_proofs.values(){rule_roots.extend(proof["actualTransitiveSourceDependencyExpressionIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 let(inferred,bank)=scene_context_rule_inference(s,&graph,&rule_roots,&pins).unwrap_or_else(|_|(BTreeMap::new(),s.discourse[SOURCE_RULE_BANK].clone()));
 let bank_update=if bank["digest"]!=s.discourse[SOURCE_RULE_BANK]["digest"]&&bank.is_object(){seal(json!({"schema":"asterion.control.source-rule-bank-observation/1","originalSource":s.source,"originalUtteranceSha256":hash(&s.text),"previousBankDigest":s.discourse[SOURCE_RULE_BANK]["digest"],"bank":bank,"externalEffectsAuthorized":false}))?}else{Value::Null};
 for (root,proof) in &mut source_proofs{
  let premises=std::iter::once(root.as_str()).chain(proof["actualTransitiveSourceDependencyExpressionIds"].as_array().into_iter().flatten().filter_map(Value::as_str));
  let applied=premises.filter_map(|id|inferred.get(id).map(|p|json!({"actualQualifiedSourceCandidate":id,"actualConditionalRuleProof":p}))).collect::<Vec<_>>();
  let contrary=applied.iter().any(|r|matches!(r["actualConditionalRuleProof"]["actualSourceInferenceState"].as_str(),Some("contested"|"conditionally-contrary")));
  proof["actualIndependentConditionalSourceRuleEvidence"]=json!(applied);
  proof["actualIndependentSourceRuleContraryEvidence"]=json!(contrary);
 }
 let mut proofs=vec![];let mut unresolved=vec![];
 for id in wanted{if let Some(root)=roots.get(id){if let Some(proof)=source_proofs.get(root){proofs.push(json!({"actualOriginalSceneRelationId":id,"actualTypedSourceProof":proof}));}else{unresolved.push(id.to_owned());}}else{unresolved.push(id.to_owned());}}
 let hypotheses=scene["objectiveInterpretation"]["actualRelevantSemanticHypothesisAssessments"].as_array().into_iter().flatten().filter_map(|row|row["actualSemanticHypothesisId"].as_str().or_else(||row["hypothesisId"].as_str())).filter_map(|id|roots.get(id).and_then(|root|source_proofs.get(root)).map(|proof|json!({"actualOriginalSceneHypothesisId":id,"actualTypedSourceProof":proof}))).collect::<Vec<_>>();
 let obligations=scene["objectiveInterpretation"]["actualExplicitSourceObligationAnswers"].as_array().into_iter().flatten().enumerate().map(|(index,row)|{
  let root=roots.get(&format!("obligation:{index}"));
  let proof=root.and_then(|id|source_proofs.get(id));
  let missing_relations=row["actualSelectedSourceRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id|!roots.contains_key(*id)).collect::<Vec<_>>();
  let missing_occurrences=row["actualSelectedSourceOccurrenceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id|!roots.contains_key(&format!("occurrence:{id}"))).collect::<Vec<_>>();
  json!({"actualOriginalSourceObligationRowOrdinal":index,"actualExactOriginalSourceObligationRowIdentity":original_visual_obligation_identity(row),"actualOriginalObjectiveSpan":row["actualOriginalObjectiveSpan"],"actualAcquiredObligationKind":row["actualAcquiredObligationKind"],"actualCanonicalObligationReadingProof":proof,"unresolvedOriginalRelationIds":missing_relations,"unresolvedOriginalOccurrenceIds":missing_occurrences,"originalObjectiveFulfillmentIndependentlyEstablished":false})
 }).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.native-unified-scene-meaning-proof/1","actualCanonicalMeaningGraphDigest":digest("control.meaning.actual-selected-scene",&json!(graph))?,"actualDemandScopedProjection":demand.is_some(),"actualAdmittedSourceProofExpressions":roots.len(),"actualSelectedSourceRelationProofs":proofs,"actualSelectedSourceHypothesisProofs":hypotheses,"actualOriginalObligationProofs":obligations,"actualNativeSourceRuleRetentionCursor":bank_update,"unresolvedOriginalRelationIds":unresolved,"originalScopeAndAlternativesPreserved":true,"actualWorldIdentityEstablished":false,"externalEffectsAuthorized":false}))
}
/// Bind each claimed source-qualified obligation to the independently
/// checked original source dependency closure. Keep partial useful
/// interpretations, but never let a successful observer's answer certify
/// its own support or silently discard the original unresolved scope.
pub(super) fn qualify_visual_obligation_answers(reading:&mut Value,canonical:&Value)->Result<Value,String>{
 let mut exact=BTreeMap::<usize,Vec<&Value>>::new();
 for proof in canonical["actualOriginalObligationProofs"].as_array().into_iter().flatten(){
  if let Some(i)=proof["actualOriginalSourceObligationRowOrdinal"].as_u64().and_then(|v|usize::try_from(v).ok()){exact.entry(i).or_default().push(proof);}
 }
 let Some(rows)=reading["actualIndependentSourceObligationAnswers"].as_array_mut()else{return Ok(Value::Null);};
 let mut unresolved=Vec::new();let mut original_source_qualified=0usize;let mut independently_bound=0usize;let mut claim_lost=0usize;
 for (i,row) in rows.iter_mut().enumerate(){
  let identity=original_visual_obligation_identity(row);let proof=exact.get(&i).filter(|v|v.len()==1).map(|v|v[0]).filter(|p|!identity.is_empty()&&p["actualExactOriginalSourceObligationRowIdentity"]==identity&&p["actualOriginalObjectiveSpan"]==row["actualOriginalObjectiveSpan"]&&p["actualAcquiredObligationKind"]==row["actualAcquiredObligationKind"]);
  let prior=row["actualSourceObligationState"]=="source-qualified";if prior{original_source_qualified+=1;}
  let claimed=matches!(row["actualSourceObligationState"].as_str(),Some("source-qualified"|"conditional-source-joint-binding"|"conditional-source-contextual-explanation"|"conditional-source-counterfactual"|"conditional-source-reference-interpretation-alternative"));
  let covered=proof.is_some_and(|p|{
   let native=&p["actualCanonicalObligationReadingProof"];
   native.is_object()&&native["status"]=="competing-source-interpretation"&&native["actualSourceCompositionClosureComplete"]==true&&native["actualIndependentSourceRuleContraryEvidence"]!=true&&native["actualQualifiedSourceExpressionSupport"]["status"]=="supported"&&p["unresolvedOriginalRelationIds"].as_array().is_some_and(Vec::is_empty)&&p["unresolvedOriginalOccurrenceIds"].as_array().is_some_and(Vec::is_empty)&&native["actualSourceDependencyExpressionIds"].as_array().is_some_and(|v|!v.is_empty())
  });
  if prior&&covered{independently_bound+=1;}
  if claimed&&!covered{
   let contradicted=proof.is_some_and(|p|p["actualCanonicalObligationReadingProof"]["actualIndependentSourceRuleContraryEvidence"]==true);
   row["actualEarlierObserverSourceObligationState"]=row["actualSourceObligationState"].clone();
   row["actualSourceObligationState"]=json!(if contradicted{"conditional-source-interpretation-contradicted-by-qualified-rule"}else{"canonical-source-dependency-unresolved"});
   row["answerText"]=json!(format!("{} Provisional source observer reading: {}",if contradicted{"Independent retained source-rule evidence opposes this reading."}else{"The original source dependency closure for this interpretation is incomplete."},row["answerText"].as_str().unwrap_or("No qualified conclusion.")));
   claim_lost+=1;
  }
  row["actualOriginalSourceObligationRowOrdinal"]=json!(i);row["actualExactOriginalSourceObligationRowIdentity"]=json!(identity);
  if !covered{unresolved.push(json!({"actualOriginalObjectiveSpan":row["actualOriginalObjectiveSpan"],"actualOriginalObjectiveClause":row["actualOriginalObjectiveClause"],"actualAcquiredObligationKind":row["actualAcquiredObligationKind"],"previouslyClaimedSourceQualification":prior,"actualCanonicalSourceProofMissingOrCompeting":true}));}
  if let Some(p)=proof{let acquired=&p["actualCanonicalObligationReadingProof"]["actualIndependentConditionalSourceRuleEvidence"];if acquired.as_array().is_some_and(|v|!v.is_empty()){row["actualIndependentConditionalSourceRuleInference"]=acquired.clone();}}
  row["actualCanonicalOriginalSourceDependencyProof"]=proof.map(|p|p["actualCanonicalObligationReadingProof"].clone()).unwrap_or(Value::Null);
  row["actualCanonicalSourceDependencyClosureAvailable"]=json!(covered);row["independentOriginalObjectiveFulfillmentEstablished"]=json!(false);
 }
 let total=rows.len();reading["actualInitialObserverSourceQualifiedObligationCount"]=json!(original_source_qualified);reading["actualSourceQualifiedObligationCount"]=json!(independently_bound);reading["actualAllObligationsSourceQualified"]=json!(total>0&&independently_bound==total);reading["actualIndependentObjectiveFulfillmentEstablished"]=json!(false);
 Ok(json!({"actualClaimedSourceQualifiedBeforeCanonicalProof":original_source_qualified,"actualSourceQualifiedObligationsWithCanonicalDependencies":independently_bound,"actualEarlierSourceQualificationDowngradedCount":claim_lost,"actualUnresolvedOriginalObligationProofScopes":unresolved,"originalObjectiveIndependentlyFulfilled":false}))
}
/// Source-bound acquisition input for native Research/Lab/skill/connector
/// deliberation. It exposes the actual current accepted graph and typed
/// unknowns; no old goal, source permission or execution authority is
/// imported merely because a related concept appeared in memory.
pub(super) fn accepted_context_projection(s:&Interaction)->Result<Value,String>{
 let Some((graph,roots))=current(s)?else{return Ok(Value::Null);};
 let mut pending=roots.clone();let mut visited=BTreeSet::new();let mut unknown=vec![];let mut goals=vec![];let mut class_constraints=vec![];let mut concept_candidates=vec![];let mut queries=vec![];let mut structured_sources=vec![];let mut formal_scopes=vec![];
 while let Some(id)=pending.pop(){if !visited.insert(id.clone()){continue;}let Some(node)=graph.expressions.get(&id)else{continue;};
  match &node.expression{
   Expression::Unresolved{original_scope_digest,reason}=>unknown.push(json!({"expressionId":id,"originalScopeDigest":original_scope_digest,"reason":reason,"sourcePinIds":node.source_pins,"actualQualification":node.qualification})),
   Expression::SourceRole{predicate,roles,original_scope_digest} if node.qualification==Qualification::Unresolved=>unknown.push(json!({"expressionId":id,"originalSourcePredicate":predicate,"typedSourceRoles":roles,"originalScopeDigest":original_scope_digest,"sourcePinIds":node.source_pins,"actualQualification":node.qualification})),
   Expression::Goal{desired,conditions,constraints}=>goals.push(json!({"expressionId":id,"actualTypedDesiredExpression":desired,"actualOriginalDesiredAtoms":graph.exact_atoms(desired),"actualConditionExpressionIds":conditions,"actualConstraintExpressionIds":constraints,"sourcePinIds":node.source_pins,"desiredNotObserved":true})),
   Expression::QueryScope{class_constraints:required,..}=>class_constraints.extend(required.iter().map(|r|json!({"actualVariableTerm":r.variable_term,"actualClassTerm":r.class_term,"actualOriginalTypeDescriptor":r.original_descriptor,"actualRolePosition":r.original_role_position}))),
   Expression::Speech{force,content,..} if matches!(force,SpeechForce::Question|SpeechForce::Explain|SpeechForce::Count|SpeechForce::Alternative)=>{
    let mut typed=Vec::new();let mut queue=vec![content.clone()];let mut examined=BTreeSet::new();while let Some(at)=queue.pop(){if !examined.insert(at.clone()){continue;}if let Some(row)=graph.expressions.get(&at){if let Expression::Atom{atom,predicate_term,argument_terms}= &row.expression{typed.push(json!({"expressionId":at,"actualPredicateTermId":predicate_term,"actualPredicate":atom.predicate,"actualArgumentTermIds":argument_terms,"actualArgumentRoleTypes":argument_terms.iter().map(|id|graph.terms.get(id).map(|t|match &t.term{TermKind::Entity{..}=>"entity",TermKind::Concept{..}=>"concept",TermKind::Event{..}=>"event",TermKind::Variable{..}=>"variable",TermKind::Literal{..}=>"literal",TermKind::Structure{..}=>"structured-value",TermKind::Proposition{..}=>"proposition"})).collect::<Vec<_>>(),"originalNegativePolarity":atom.negative}));}queue.extend(row.expression.children().into_iter().map(str::to_owned));}}
    let exact=graph.exact_atoms(content).or_else(||graph.expressions.get(content).and_then(|r|if let Expression::QueryScope{content,..}=&r.expression{graph.exact_atoms(content)}else{None}));
    queries.push(json!({"expressionId":id,"speechForce":force,"sourcePinIds":node.source_pins,"actualExactQueryAtoms":exact,"actualTypedPredicateAndArgumentIds":typed,"originalSourceByteSpan":node.source_pins.iter().find_map(|p|graph.sources.get(p).filter(|p|p.modality==Modality::OwnerUtterance).and_then(|p|p.original_byte_span)),"actualCurrentProofStatus":s.answers["status"],"privateActualValuesNotPublicResearchQuery":true}));
   },
   Expression::SourceRole{predicate,roles,original_scope_digest} if predicate.starts_with("native-formal:")=>formal_scopes.push(json!({"expressionId":id,"actualFormalOperation":predicate,"actualTypedFormalRoleIdentities":roles,"actualOriginalFormalScopeDigest":original_scope_digest,"actualCurrentProofStatus":s.answers["status"],"sourcePinIds":node.source_pins,"worldFactsAsserted":false})),
   Expression::Atom{atom,predicate_term,argument_terms} if node.qualification==Qualification::SourceAttributed&&atom.predicate.starts_with("binary-source:")=>structured_sources.push(json!({"expressionId":id,"actualAttributedPredicate":atom.predicate,"actualPredicateTermId":predicate_term,"actualArgumentTermIds":argument_terms,"sourcePinIds":node.source_pins,"nativeWorldFactsAsserted":false})),
   _=>{}
  }
  if node.qualification==Qualification::Unresolved||node.qualification==Qualification::CompetingInterpretation||matches!(&node.expression,Expression::Speech{..}){
   pending.extend(graph.context_links.iter().filter(|l|l.from==id&&l.kind==ContextLinkKind::SupportingEvidence).map(|l|l.to.clone()));
  }
  if let Expression::SourceRole{predicate,roles,original_scope_digest}= &node.expression{if node.qualification==Qualification::CompetingInterpretation{
    let lexical=predicate=="acquired-original-lexical-role-concept-candidate";
    let concepts=roles.iter().filter_map(|r|{
      let term=graph.terms.get(&r.term)?;
      let TermKind::Concept{namespace,identity}=&term.term else{return None;};
      Some(json!({"actualOriginalConceptNamespace":namespace,"actualOriginalCandidateConceptIdentity":identity,"actualRole":r.role,"originalSourceSpan":r.original_span}))
    }).collect::<Vec<_>>();
    let grammatical=roles.iter().find(|r|r.role=="acquired-original-grammatical-role").and_then(|r|graph.terms.get(&r.term)).and_then(|term|
      if let TermKind::Literal{value}=&term.term{value.as_str()}else{None});
    concept_candidates.push(json!({"expressionId":id,"sourceRole":predicate,"actualTypedRoles":roles.iter().map(|r|json!({"role":r.role,"term":graph.terms.get(&r.term),"sourceSpan":r.original_span})).collect::<Vec<_>>(),
      "actualOriginalCandidateNativeConceptIdentities":concepts,"actualOriginalAcquiredGrammaticalRole":grammatical,"actualAcquiredLexicalDomainContextCandidate":lexical,
      "originalScopeDigest":original_scope_digest,"sourcePinIds":node.source_pins,"senseSelected":false}));
  }}
  pending.extend(node.expression.children().into_iter().map(str::to_owned));
 }
 // Unselected dictionary senses are contextual information, not an
 // intrinsic competence gap for every ordinary understood word. Only
 // genuine meaning ambiguity or an unresolved original role requires a
 // new disambiguation acquisition. Retain the other concept territories
 // for later transferable interpretation and strategy learning.
 let unresolved_semantics=s.meaning.is_null()||s.meaning["act"].is_null()||
      s.interpretations.as_array().is_some_and(|v|v.len()>1)||unknown.iter().any(|r|r["originalSourcePredicate"].is_string());
 for row in &mut concept_candidates{if row["actualAcquiredLexicalDomainContextCandidate"]==true{
    row["actualMaterialOriginalRoleBindingRequired"]=json!(unresolved_semantics);
    row["actualSourceConceptDomainRetainedWithoutForcingAcquisition"]=json!(!unresolved_semantics);
 }}
 let prior_structured_entities=if s.evidence.has_reviewed_static_artifact(){super::binary_meaning::retained_source_entities(s)?}else{Value::Null};
 let source_pins=visited.iter().filter_map(|id|graph.expressions.get(id)).flat_map(|node|node.source_pins.iter().cloned()).collect::<BTreeSet<_>>();
 let pins=source_pins.iter().filter_map(|id|graph.sources.get(id).map(|p|json!({"pinIdentity":id,"actualSourcePin":p}))).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.accepted-native-meaning-acquisition-input/1","actualOriginalOwnerSource":s.source,"actualAcceptedMeaningDigest":meaning_digest(s)?,"actualCurrentGraphDigest":digest("control.meaning.actual-current-graph",&json!(graph))?,"actualPrimaryExpressionIds":roots,"actualTypedUnresolvedScopes":unknown,"actualTypedQueryScopes":queries,"actualFormalOperationScopes":formal_scopes,"actualReviewedStructuredSourceExpressions":structured_sources,"actualPreviousStructuredSourceRoleContext":prior_structured_entities,"actualSourceConceptCandidates":concept_candidates,"actualOriginalMeaningAdmitted":!s.meaning.is_null(),"actualTypedDesiredGoals":goals,"actualTypedClassConstraints":class_constraints,"actualCurrentSourcePins":pins,"actualCurrentNativeProofStatus":s.answers["status"],"goalAchievementNotEstablished":true,"externalEffectsAuthorized":false}))
}
/// Compile the actual independently admitted source conditional/modal
/// clauses into typed source scope expressions before the existing exact
/// guard aligner consumes them. Original clause receipts remain the input
/// to the native role proof; no flattened atom or assumed truth replaces
/// their full source morphology/conditions.
pub(super) fn canonical_document_scope_rows(s:&Interaction,composition:&Value)->Result<Option<Vec<Value>>,String>{
 if composition["sourcePermissionsRevalidated"]!=true{return Ok(None);}
 let Some(original_rows)=composition["actualAttributedOperatorScopes"].as_array()else{return Ok(None);};if original_rows.is_empty(){return Ok(None);}
 let mut graph=graph_for(s)?;let mut out=vec![];
 for original in original_rows{
  let receipt=&original["originalSourceReceipt"];
  let Some(full)=composition["revalidatedOriginalClauseReceipts"].as_array().into_iter().flatten().find(|r|r["actualOriginalSourceRoot"]==receipt["actualOriginalSourceRoot"]&&r["actualOriginalSourceSha256"]==receipt["actualOriginalSourceSha256"]&&r["actualOriginalSourceScopeDigest"]==receipt["actualOriginalSourceScopeDigest"]&&r["exactOriginalClauseByteSpan"]==receipt["exactOriginalClauseByteSpan"]&&r["exactOriginalClauseSha256"]==receipt["exactOriginalClauseSha256"])else{return Ok(None);};
  let Some(root)=full["actualOriginalSourceRoot"].as_str()else{return Ok(None);};let Some(sha)=full["actualOriginalSourceSha256"].as_str()else{return Ok(None);};let Some(scope_digest)=full["actualOriginalSourceScopeDigest"].as_str()else{return Ok(None);};let Some(raw)=full["exactOriginalClauseText"].as_str()else{return Ok(None);};
  if full["exactOriginalClauseSha256"]!=hash(raw){return Err("E_INTEGRITY: revalidated original source role clause bytes".into());}
  let source=SourcePin{root:root.into(),modality:Modality::OriginalDocument,sha256:Some(sha.into()),sha256_kind:Some("original-document-bytes".into()),scope_digest:Some(scope_digest.into()),original_byte_span:decode(&full["exactOriginalClauseByteSpan"],"exact source conditional span").ok(),original_time_interval_us:None,model_revision:None,receipt_digest:Some(hash(raw))};let pin=graph.add_source(source)?;
  let meaning=&original["exactSourceOperatorScope"];let sc=scope(s,ScopeMode::SourceAttributed,root,&digest("control.meaning.source-clause-context",receipt)?,meaning["originalSourceLanguage"].as_str().unwrap_or("en"),None)?;
  let Some(expression)=attributed_scope_expression(&mut graph,&sc,meaning,&pin)?else{return Ok(None);};
  graph.admit_alternative(expression.clone(),pin.clone(),digest("control.meaning.actual-original-source-operator",meaning)?,if meaning["alternativeScopeAgreement"]==true{Admission::IndependentlyAdmitted}else{Admission::CompetingCompleteReading},semantic_position(s),None)?;
  let mut row=original.clone();row["actualCanonicalMeaningExpression"]=json!(expression);row["actualCanonicalSourcePinIdentity"]=json!(pin);out.push(row);
 }
 graph.validate()?;
 // The source clause resolver uses the same canonical composition
 // witnesses as the visual/structured adapters. The guard remains
 // embedded; the proof attests whole source scope, not its world truth.
 let available=graph.sources.keys().cloned().collect::<BTreeSet<_>>();
 let roots=out.iter().filter_map(|r|r["actualCanonicalMeaningExpression"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let proofs=graph.source_qualified_proofs_with_live_knowledge(&roots,&available,&s.knowledge,s.time);
 for row in &mut out{let Some(root)=row["actualCanonicalMeaningExpression"].as_str()else{return Ok(None);};let Some(proof)=proofs.get(root)else{return Ok(None);};row["actualCanonicalSourceCompositionProof"]=proof.clone();}
 Ok(Some(out))
}
/// Complete backward-closure demand for an ordinary source-independent
/// grounded factual inquiry. Richer typed, temporal, causal, explanatory,
/// reviewed-source, modal or conditional purposes deliberately retain the
/// full incumbent closure until all their dependencies are represented.
pub(super) fn demand_atoms(s:&mut Interaction)->Result<Option<Vec<Atom>>,String>{
 if s.meaning["act"]!="query"||s.meaning["explain"]==true||!s.evidence.is_empty()||s.meaning["sourcePragmaticRoleReferences"].is_array(){return Ok(None);}
 let Some(original)=s.meaning.as_object()else{return Ok(None);};
 // The native admitted simple relational speech-act contract. Do not
 // infer completeness merely from the presence of an atoms field.
 if original.keys().any(|k|!matches!(k.as_str(),"act"|"atoms"|"composition"|"sourceRoleParticipants"|"sourcePragmaticRoleReferences"|"sourceOwnerLexicalEvidence"|"coordination"|"originalUtteranceSource"|"utteranceSource"|"openSourceAdmission"|"roleEquivalenceTransfer"|"sourceCanonicalRoleAlternation"|"sourceMultiwordPredicateWitness"|"actualOriginalRoleQueryMeaning"|"actualOriginalSourceRoleParticipantWitnesses"|"actualAllRoleFactorsResolvedWithoutAnswerSelection"|"actualOriginalRoleSenseAssessments"|"actualOwnerSelectedOriginalSenseContinuation")){return Ok(None);}
 if s.meaning["composition"].as_str().is_some_and(|v|!matches!(v,"relational-discourse/1"|"asterion.control.open-dialogue-frame/1")){return Ok(None);}
 if !s.meaning["coordination"].is_null()&&s.meaning["coordination"]!="conjunction"{return Ok(None);}
 let Some((graph,roots))=ensure_current(s)?else{return Ok(None);};let [root]=roots.as_slice()else{return Ok(None);};let Some((force,atoms))=graph.exact_native_query(root)else{return Ok(None);};
 if force!=SpeechForce::Question||atoms.is_empty()||atoms.iter().any(|a|a.validate(true).is_err()||a.predicate.starts_with("event_")||a.arguments.iter().any(|v|v.get("proposition").is_some())){return Ok(None);}
 let exact=actual_atoms(&s.meaning["atoms"]);if exact.as_ref()!=Some(&atoms){return Err("E_INTEGRITY: native demand graph differs from admitted factual query".into());}
 let mut demand=atoms;
 if let Some(transfers)=s.meaning["roleEquivalenceTransfer"].as_array(){
  if s.meaning["actualAllRoleFactorsResolvedWithoutAnswerSelection"]!=true{return Ok(None);}
  let original=&s.meaning["actualOriginalRoleQueryMeaning"];if original["act"]!="query"||original["explain"]==true||original["purposeExplanation"].is_object()||original["excludedBinding"].is_object()||original["sourceTypedAnswerConstraint"].is_object()||original["sourceTypedAnswerConstraints"].is_array(){return Ok(None);}
  let Some(old)=actual_atoms(&original["atoms"])else{return Ok(None);};if old.iter().any(|a|a.validate(true).is_err()||a.predicate.starts_with("event_")||a.arguments.iter().any(|v|v.get("proposition").is_some())){return Ok(None);}
  let active_pins=graph.sources.keys().cloned().collect::<BTreeSet<_>>();
  let actual_mappings=graph.context_links.iter().filter(|l|l.from==*root&&l.kind==ContextLinkKind::SourceDependency).map(|l|l.to.clone()).collect::<BTreeSet<_>>();
  let qualified_mappings=graph.source_qualified_proofs_with_live_knowledge(&actual_mappings,&active_pins,&s.knowledge,s.time);
  for row in transfers{let(Ok(from),Ok(to))=(decode::<Atom>(&row["originalAtom"],"original demand source role"),decode::<Atom>(&row["transformedAtom"],"qualified demand target role"))else{return Ok(None);};if row["sourceDisjointValidated"]!=true||row["worldFactsAsserted"]!=false||!old.contains(&from)||!demand.contains(&to){return Ok(None);}
   let covered=graph.context_links.iter().filter(|l|l.from==*root&&l.kind==ContextLinkKind::SourceDependency).any(|l|qualified_mappings.get(&l.to).is_some_and(|proof|proof["actualSourceCompositionClosureComplete"]==true&&proof["actualQualifiedSourceExpressionSupport"]["status"]=="supported")&&graph.expressions.get(&l.to).is_some_and(|node|matches!(&node.expression,Expression::RoleEquivalence{original,projected,source_disjoint_qualified:true,..}if graph.exact_atoms(original).is_some_and(|a|a==vec![from.clone()])&&graph.exact_atoms(projected).is_some_and(|a|a==vec![to.clone()]))));
   if !covered{return Ok(None);}
  }
  for atom in old{if !demand.contains(&atom){demand.push(atom);}}
 }
 // This is a closure demand set, NOT a new conjunction or assertion.
 Ok(Some(demand))
}

/// Response construction works on the exact accepted graph extended by
/// current proof witnesses, before the terminal discourse observer.
pub(super) fn response_graph(s:&mut Interaction)->Result<Option<(MeaningGraph,Vec<String>)>,String>{
 let Some((mut graph,roots))=ensure_current(s)?else{return Ok(None);};let Some(pin)=graph.sources.iter().find(|(_,p)|p.root==s.source&&p.modality==Modality::OwnerUtterance).map(|(id,_)|id.clone())else{return Ok(None);};
 match add_actual_proofs(s,&mut graph,&roots,&pin){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}
 let delivery=current_voice_delivery(s)?;
 if let (Some(root),Some(sha))=(delivery["actualVoiceSourceRoot"].as_str(),delivery["actualOriginalPcmSha256"].as_str()){
  let body=digest("control.meaning.current-voice-context",&delivery)?;
  let voice_pin=graph.add_source(SourcePin{root:root.into(),modality:Modality::Audio,sha256:Some(sha.into()),sha256_kind:Some("original-accepted-pcm-bytes".into()),scope_digest:Some(body.clone()),original_byte_span:None,original_time_interval_us:None,model_revision:None,receipt_digest:Some(body.clone())})?;
  let sc=scope(s,ScopeMode::Reported,root,&body,&s.language,s.time)?;
  let id=expr(&mut graph,&sc,Expression::SourceObservation{content:None,modality:Modality::Audio,occurrence:None,receipt_digest:body},Qualification::SourceAttributed,&voice_pin)?;
  for request in &roots{graph.link(request,&id,ContextLinkKind::SourceDependency,BTreeSet::from([pin.clone(),voice_pin.clone()]))?;}
 }
 graph.validate()?;Ok(Some((graph,roots)))
}
/// Read-only delivery revalidation. Terminal observation moves the
/// current admitted graph into retained context, so reopen that exact
/// original source and meaning digest when (and only when) it is the
/// same observed turn. No new interpretation or authority is admitted.
pub(super) fn current_response_proof_graph(s:&Interaction,requested_root:&str)->Result<Option<(MeaningGraph,Vec<String>)>,String>{
 let (mut graph,roots,retained_proofs)=if let Some((graph,roots))=current(s)?{(graph,roots,false)}else{
  if s.discourse[CONTEXT]["lastOriginalOwnerSource"]!=s.source{return Ok(None);}
  let Some(mut graph)=retained(s)?else{return Ok(None);};graph.set_resource_budget(graph_budget(s))?;
  let identity=meaning_digest(s)?;let original=hash(&s.text);let span=original_span(s);
  let alternatives=graph.alternatives.iter().filter(|a|a.original_meaning_digest==identity&&a.original_span==span&&a.admission==Admission::IndependentlyAdmitted&&graph.sources.get(&a.original_source_pin).is_some_and(|p|p.root==s.source&&p.modality==Modality::OwnerUtterance&&p.sha256.as_deref()==Some(original.as_str()))).map(|a|a.expression.clone()).collect::<BTreeSet<_>>();
  if alternatives.len()!=1||!alternatives.contains(requested_root){return Ok(None);}(graph,alternatives.into_iter().collect(),true)
 };
 if roots.len()!=1||roots[0]!=requested_root{return Ok(None);}
 let Some(pin)=graph.alternatives.iter().find(|a|a.expression==requested_root&&graph.sources.get(&a.original_source_pin).is_some_and(|p|p.root==s.source&&p.modality==Modality::OwnerUtterance)).map(|a|a.original_source_pin.clone())else{return Ok(None);};
 if !retained_proofs{match add_actual_proofs(s,&mut graph,&roots,&pin){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}graph.validate()?;}Ok(Some((graph,roots)))
}
/// Native accepted voice candidates are source context, not recognition
/// truth or evidence of successful previous reply delivery. Only the exact
/// current original utterance and current lease may inform response design.
pub(super) fn current_voice_delivery(s:&Interaction)->Result<Value,String>{
 let all=s.evidence.original_voice_facts().collect::<Vec<_>>();let mut found=Vec::new();
 for (root,rows) in &all{
  let Some(candidate)=rows.iter().find(|r|r.valid.contains(s.time)&&r.sources.len()==1&&r.sources[0]==*root&&r.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"&&r.atom.arguments.get(1).is_some_and(|v|v["actualNativeUtteranceSource"]==s.source&&v["actualRecognitionCandidateText"]==s.text&&v["speechRecognitionTruthOrGeneralCompetenceEstablished"]==false))else{continue;};
  let Some(capture)=rows.iter().find(|r|r.valid.contains(s.time)&&r.sources.len()==1&&r.sources[0]==*root&&r.atom.predicate=="preview_reviewed_foreground_pcm_capture_receipt")else{continue;};
  let r=&candidate.atom.arguments[1];let source=&capture.atom.arguments[1];let pcm=&source["actualForegroundPcmCaptureReceipt"];let v=&r["actualPreviousReplyDeliveryInterruption"];
  let prior=v["actualPreviousReviewedVoiceSourceRoot"].as_str().and_then(|p|all.iter().find(|(root,_)|*root==p));
  let interruption=if super::source_native_voice_revision::interruption_valid(v,pcm)&&prior.is_some_and(|(_,rows)|rows.iter().any(|f|f.atom.predicate=="preview_reviewed_foreground_pcm_capture_receipt"&&f.valid.contains(s.time)&&f.atom.arguments.get(1).is_some_and(|p|super::source_native_voice_revision::same_foreground_scope(source,p)&&p["actualForegroundPcmCaptureReceipt"]["actualNativeVoiceTurnEpoch"]==v["actualPreviousHostVoiceTurnEpoch"]))) {v.clone()}else{Value::Null};
  let prefix=&r["actualNativeAcousticPrefixRevision"];let accepted=super::source_native_voice_revision::validated(prefix,pcm,r);
  found.push(json!({"actualVoiceSourceRoot":root,"actualFinalCandidateFactId":candidate.id,"actualAcceptedCaptureFactId":capture.id,"actualOriginalPcmSha256":pcm["actualPcm16LittleEndianSha256"],"actualFinalRecognitionCandidateSha256":r["actualRecognitionCandidateTextSha256"],"actualAcousticPrefixRevisionDigest":if accepted{json!(digest("control.meaning.voice-prefix-revision",prefix)?)}else{Value::Null},"actualCaptureCompletionReason":pcm["actualCaptureCompletionReason"],"actualPriorCandidateCount":if accepted{json!(prefix["actualObservedPrefixHypotheses"].as_array().map_or(0,Vec::len))}else{Value::Null},"speechCompletionEstablished":false,"actualPriorReplyInterruption":interruption,"previousReplyFullyHeardEstablished":false,"nativeSpeechTruthEstablished":false,"partialHypothesesUsedAsMeaning":false}));
 }
 Ok(if found.len()==1{let mut result=found.pop().unwrap();let acoustic=super::live_ordinary_voice_source::delivery(s);if acoustic["actualOriginalPcmSha256"]==result["actualOriginalPcmSha256"]&&acoustic["actualFinalRecognitionCandidateSha256"]==result["actualFinalRecognitionCandidateSha256"]{for key in ["actualNativeConditionalSemanticRevisionComparison","actualFinalNativeMeaningCompared","actualFinalAcousticMeaningComparison","actualFinalContextualAcousticAlternatives"]{if let Some(v)=acoustic.get(key){result[key]=v.clone();}}}result}else if found.is_empty(){super::live_ordinary_voice_source::delivery(s)}else{Value::Null})
}

pub(super) fn frontier_graph(s:&Interaction)->Result<Option<(MeaningGraph,Vec<String>)>,String>{
 let Some((g,roots))=current(s)?else{return Ok(None);};if roots.is_empty()||roots.iter().any(|r|g.expressions.get(r).is_none_or(|n|n.qualification!=Qualification::Unresolved)){return Ok(None);}Ok(Some((g,roots)))
}
/// A local owner sense choice is a typed source-context revision with two
/// original sources, not a new factual predicate or global lexical rule.
pub(super) fn narrow_frontier(s:&mut Interaction,before:&Value,after:&Value)->Result<bool,String>{
 if !contextual_owner_source(s,&s.source)||before["originalSource"]!=after["originalSource"]||before["choiceExpression"]!=after["choiceExpression"]||before["actualOptions"]!=after["actualOptions"]||before["actualProjectIdentity"]!=json!(project_identity(s))||s.discourse[CONTEXT]["lastOriginalOwnerSource"].as_str()!=before["actualPromptSource"].as_str(){return Ok(false);}
 let displayed=if ephemeral_elysium_context(s).is_some(){let Some(pin)=super::meaning_frontier::reviewed_display(s,before)else{return Ok(false);};if after["actualPriorNarrowingSelections"].as_array().and_then(|v|v.last()).is_none_or(|r|r["actualPriorReviewedDisplaySourceRoot"]!=pin.root){return Ok(false);}Some(pin)}else{if before["actualEphemeralElysiumContextOnly"]==true{return Ok(false);}None};
 let Some(previous)=before["originalSource"].as_str()else{return Ok(false);};let Some(choice)=before["choiceExpression"].as_str()else{return Ok(false);};let Some(mut graph)=retained(s)?else{return Ok(false);};graph.set_resource_budget(graph_budget(s))?;
 let Some(old_pin)=graph.sources.iter().find(|(_,p)|p.root==previous&&p.modality==Modality::OwnerUtterance&&p.sha256.as_deref()==before["originalUtteranceSha256"].as_str()).map(|(id,_)|id.clone())else{return Ok(false);};
 let Some(original)=graph.expressions.get(choice)else{return Ok(false);};let Expression::Any{children}=&original.expression else{return Ok(false);};if original.scope.project_identity!=project_identity(s)||!original.source_pins.contains(&old_pin){return Ok(false);}
 let Some(selected)=after["actualRemainingSenseIds"].as_array()else{return Ok(false);};let Some(prior)=before["actualRemainingSenseIds"].as_array()else{return Ok(false);};if selected.len()<2||selected.len()>=prior.len()||selected.iter().any(|id|!prior.contains(id)){return Ok(false);}
 let labels=before["actualPresentedOptions"].as_array().into_iter().flatten().map(|r|r["actualLabel"].clone()).collect::<Vec<_>>();let Some(index)=super::dialogue::select_option(&s.text,&labels)else{return Ok(false);};if before["actualPresentedOptions"][index]["actualSenseIds"]!=json!(selected){return Ok(false);}
 let mut roles=Vec::new();let mut selected_nodes=Vec::new();for id in selected{let Some(option)=after["actualOptions"].as_array().into_iter().flatten().find(|o|o["synset"]==*id)else{return Ok(false);};let Some(candidate)=option["candidateExpression"].as_str()else{return Ok(false);};if !children.iter().any(|v|v==candidate){return Ok(false);}let Some(n)=graph.expressions.get(candidate)else{return Ok(false);};let Expression::SourceRole{roles:candidate_roles,..}=&n.expression else{return Ok(false);};let Some(role)=candidate_roles.iter().find(|r|r.role=="source-lexical-sense-candidate")else{return Ok(false);};if !matches!(graph.terms.get(&role.term).map(|t|&t.term),Some(TermKind::Concept{namespace,identity})if namespace=="original-lexical-synset"&&Some(identity.as_str())==id.as_str()){return Ok(false);}if roles.is_empty(){let Some(form)=candidate_roles.iter().find(|r|r.role=="exact-source-form")else{return Ok(false);};roles.push(form.clone());}roles.push(role.clone());selected_nodes.push(candidate.to_owned());}
 let mut pins=original.source_pins.clone();let owner=graph.add_source(owner_pin(s,original_span(s)))?;pins.insert(owner.clone());if let Some(display)=displayed{pins.insert(graph.add_source(display)?);}let binder=digest("control.meaning.owner-source-sense-narrowing",&json!([s.source,before,selected]))?;let sc=scope(s,ScopeMode::Reported,previous,&binder,&s.language,s.time)?;
 let node=graph.add_expression(&sc,Expression::SourceRole{predicate:"owner-selected-original-concept-subset".into(),roles,original_scope_digest:binder},Qualification::ExplicitOwnerStatement,pins.clone())?;
 graph.link(&node,choice,ContextLinkKind::SupportingEvidence,pins.clone())?;for candidate in selected_nodes{graph.link(&node,&candidate,ContextLinkKind::SupportingEvidence,pins.clone())?;}
 let meaning=json!({"act":"source-local-concept-sense-narrowing","actualPriorOriginalSource":previous,"actualPreviousPromptSource":before["actualPromptSource"],"actualSelectedSourceSenseCandidates":selected,"actualSelectedMeaningExpression":node,"actualOwnerChoiceSource":s.source,"sourceScopeOnly":true,"originalMeaningStillUnresolved":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});let identity=digest("control.meaning.actual-native-input",&meaning)?;
 graph.admit_alternative(node.clone(),owner,identity.clone(),Admission::IndependentlyAdmitted,semantic_position(s),original_span(s))?;graph.validate()?;let record=seal_context(s,json!({"schema":CURRENT_SCHEMA,"originalUtteranceSource":s.source,"originalUtteranceSha256":hash(&s.text),"originalMeaningDigest":identity,"actualPrimaryRoots":[node],"graph":graph,"externalEffectsAuthorized":false}))?;
 if !serialized_extent(&record).is_ok_and(|n|n<=graph_budget(s)){return Ok(false);}s.meaning=meaning;s.discourse[CURRENT]=record;Ok(true)
}
pub(super) fn confirm_frontier(s:&mut Interaction,body:&Value,option:&Value)->Result<bool,String>{
 if !contextual_owner_source(s,&s.source)||body["originalSource"]==s.source{return Ok(false);}
 let immediate=s.discourse[CONTEXT]["lastOriginalOwnerSource"].as_str()==body["actualPromptSource"].as_str().or(body["originalSource"].as_str());
 let displayed=if ephemeral_elysium_context(s).is_some(){
  if !immediate&&option["definition"].as_str()!=Some(s.text.trim()){return Ok(false);}
  let Some(pin)=super::meaning_frontier::reviewed_display(s,body)else{return Ok(false);};Some(pin)
 }else{if !immediate&&!super::meaning_frontier::exact_delayed_choice(&s.text,body,option)||body["actualEphemeralElysiumContextOnly"]==true{return Ok(false);}None};
 let Some(mut graph)=retained(s)?else{return Ok(false);};graph.set_resource_budget(graph_budget(s))?;let Some(previous)=body["originalSource"].as_str()else{return Ok(false);};
 let Some(old_pin)=graph.sources.iter().find(|(_,p)|p.root==previous&&p.modality==Modality::OwnerUtterance&&p.sha256.as_deref()==body["originalUtteranceSha256"].as_str()).map(|(id,_)|id.clone())else{return Ok(false);};
 let Some(choice)=body["choiceExpression"].as_str()else{return Ok(false);};let Some(candidate)=option["candidateExpression"].as_str()else{return Ok(false);};
 let Some(n)=graph.expressions.get(choice)else{return Ok(false);};if n.scope.project_identity!=project_identity(s)||!matches!(&n.expression,Expression::Any{children}if children.iter().any(|v|v==candidate))||!n.source_pins.contains(&old_pin){return Ok(false);}
 let Some(n)=graph.expressions.get(candidate)else{return Ok(false);};let Expression::SourceRole{roles,..}=&n.expression else{return Ok(false);};let Some(form)=roles.iter().find(|r|r.role=="exact-source-form")else{return Ok(false);};let Some(concept)=roles.iter().find(|r|r.role=="source-lexical-sense-candidate")else{return Ok(false);};
 let Some(t)=graph.terms.get(&concept.term)else{return Ok(false);};if !matches!(&t.term,TermKind::Concept{namespace,identity}if namespace=="original-lexical-synset"&&Some(identity.as_str())==option["synset"].as_str())||json!(form.original_span)!=body["sourceSpan"]||!n.source_pins.contains(&old_pin){return Ok(false);}
 let original_roles=roles.clone();let mut pins=n.source_pins.clone();
 let mut prior_ids=body["actualOptions"].as_array().into_iter().flatten().filter_map(|r|r["synset"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();let mut prior_prompt=previous;
 for step in body["actualPriorNarrowingSelections"].as_array().into_iter().flatten(){let Some(source)=step["actualChoiceSource"].as_str()else{return Ok(false);};let Some(text)=step["actualChoiceText"].as_str()else{return Ok(false);};if !contextual_owner_source(s,source)||step["actualChoiceTextSha256"]!=hash(text)||step["actualPriorPromptSource"]!=prior_prompt||step["actualNotFinalSenseSelection"]!=true{return Ok(false);}let before=step["actualPriorRemainingSenseIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let after=step["actualSelectedRemainingSenseIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if before!=prior_ids||after.len()<2||after.len()>=before.len()||!after.is_subset(&before){return Ok(false);}
  let labels=step["actualPriorPresentedOptions"].as_array().into_iter().flatten().map(|r|r["actualLabel"].clone()).collect::<Vec<_>>();let Some(index)=super::dialogue::select_option(text,&labels)else{return Ok(false);};if step["actualPriorPresentedOptions"][index]["actualSenseIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>()!=after{return Ok(false);}
  let Some(pin)=graph.sources.iter().find(|(_,p)|p.root==source&&p.modality==Modality::OwnerUtterance&&p.sha256.as_deref()==step["actualChoiceTextSha256"].as_str()).map(|(id,_)|id.clone())else{return Ok(false);};if ephemeral_elysium_context(s).is_some(){let Some(root)=step["actualPriorReviewedDisplaySourceRoot"].as_str()else{return Ok(false);};let Some(display_pin)=graph.sources.iter().find(|(_,p)|p.root==root&&p.modality==Modality::Screen&&p.sha256.as_deref()==root.rsplit_once(':').map(|(_,sha)|sha)).map(|(id,_)|id.clone())else{return Ok(false);};pins.insert(display_pin);}else if !step["actualPriorReviewedDisplaySourceRoot"].is_null(){return Ok(false);}if !graph.expressions.values().any(|n|n.scope.original_source.as_deref()==Some(previous)&&n.scope.project_identity==project_identity(s)&&n.source_pins.contains(&pin)&&matches!(&n.expression,Expression::SourceRole{predicate,..}if predicate=="owner-selected-original-concept-subset")){return Ok(false);}pins.insert(pin);prior_ids=after;prior_prompt=source;
 }
 if body["actualRemainingSenseIds"].is_array()&&(!option["synset"].as_str().is_some_and(|id|prior_ids.contains(id))||prior_ids!=body["actualRemainingSenseIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>()){return Ok(false);}
 let owner=graph.add_source(owner_pin(s,original_span(s)))?;pins.insert(owner.clone());if let Some(display)=displayed{pins.insert(graph.add_source(display)?);}let binder=digest("control.meaning.owner-source-sense-choice",&json!([s.source,previous,candidate]))?;let sc=scope(s,ScopeMode::Reported,previous,&binder,&s.language,s.time)?;
 let node=graph.add_expression(&sc,Expression::SourceRole{predicate:"owner-confirmed-original-concept-sense".into(),roles:original_roles,original_scope_digest:binder.clone()},Qualification::ExplicitOwnerStatement,pins.clone())?;
 if !graph.link(&node,candidate,ContextLinkKind::ExplicitCorrection,pins.clone())?{return Ok(false);}
 // Link the confirmed role to the actual original unresolved clauses.
 // Keep the entire alternative set and full objective unresolved until
 // the other source obligations have independent support.
 let anchors=graph.context_links.iter().filter(|l|l.to==choice&&l.kind==ContextLinkKind::SupportingEvidence&&l.source_pins.contains(&old_pin)).filter_map(|l|graph.expressions.get(&l.from).filter(|n|n.scope.original_source.as_deref()==Some(previous)).map(|_|l.from.clone())).collect::<BTreeSet<_>>();
 for anchor in anchors{graph.link(&anchor,&node,ContextLinkKind::SupportingEvidence,pins.clone())?;}
 let meaning=json!({"act":"source-local-concept-sense-choice","actualPriorOriginalSource":previous,"actualSelectedSense":option["synset"],"actualSelectedMeaningExpression":node,"actualOwnerChoiceSource":s.source,"sourceScopeOnly":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});let identity=digest("control.meaning.actual-native-input",&meaning)?;
 graph.admit_alternative(node.clone(),owner,identity.clone(),Admission::IndependentlyAdmitted,semantic_position(s),original_span(s))?;graph.validate()?;
 let record=seal_context(s,json!({"schema":CURRENT_SCHEMA,"originalUtteranceSource":s.source,"originalUtteranceSha256":hash(&s.text),"originalMeaningDigest":identity,"actualPrimaryRoots":[node],"graph":graph,"externalEffectsAuthorized":false}))?;
 if !serialized_extent(&record).is_ok_and(|n|n<=graph_budget(s)){return Ok(false);}s.meaning=meaning;s.discourse[CURRENT]=record;Ok(true)
}

/// Exact original occurrence confirmation, obtained from the admitted
/// canonical graph, not from an unverified lexical choice or ranking.
/// The same certificate is revalidated against live retained context
/// whenever the read-only continuation is admitted.
fn frontier_choice_identity(s:&Interaction,g:&MeaningGraph,record:&Value)->Result<Option<(String,Vec<SourcePin>)>,String>{
 let Some(old)=record["actualOriginalSource"].as_str()else{return Ok(None);};let Some(choice)=record["actualChoiceSource"].as_str()else{return Ok(None);};let Some(text)=record["actualOriginalSourceText"].as_str()else{return Ok(None);};let Some(span)=decode::<[u64;2]>(&record["actualOriginalPredicateSpan"],"actual selected original predicate span").ok()else{return Ok(None);};let Some(offset)=record["actualOriginalSourceOriginOffset"].as_u64()else{return Ok(None);};
 if old==choice||!contextual_owner_source(s,old)||!contextual_owner_source(s,choice)||record["actualProjectIdentity"]!=json!(project_identity(s))||record["actualOriginalSourceSha256"]!=hash(text)||text.get(span[0]as usize..span[1]as usize)!=record["actualOriginalSourceForm"].as_str()||record["externalEffectsAuthorized"]!=false{return Ok(None);}
 let Some(original_pin)=g.sources.iter().find(|(_,p)|p.root==old&&p.modality==Modality::OwnerUtterance&&p.sha256.as_deref()==record["actualOriginalSourceSha256"].as_str()&&p.original_byte_span==Some([offset,offset.saturating_add(text.len()as u64)])).map(|(id,_)|id.clone())else{return Ok(None);};let Some(choice_pin)=g.sources.iter().find(|(_,p)|p.root==choice&&p.modality==Modality::OwnerUtterance&&p.sha256.as_deref()==record["actualChoiceTextSha256"].as_str()).map(|(id,_)|id.clone())else{return Ok(None);};
 let Some(node)=record["actualConfirmedExpression"].as_str().and_then(|id|g.expressions.get(id))else{return Ok(None);};let Some(node_id)=record["actualConfirmedExpression"].as_str()else{return Ok(None);};let Some(candidate_id)=record["actualCandidateExpression"].as_str()else{return Ok(None);};let Some(candidate)=g.expressions.get(candidate_id)else{return Ok(None);};let Expression::SourceRole{predicate,roles,..}=&node.expression else{return Ok(None);};if predicate!="owner-confirmed-original-concept-sense"||node.qualification!=Qualification::ExplicitOwnerStatement||node.scope.original_source.as_deref()!=Some(old)||node.scope.project_identity!=project_identity(s)||!node.source_pins.contains(&original_pin)||!node.source_pins.contains(&choice_pin)||!matches!(&candidate.expression,Expression::SourceRole{roles:prior,..}if prior==roles)||!g.context_links.iter().any(|l|l.from==node_id&&l.to==candidate_id&&l.kind==ContextLinkKind::ExplicitCorrection&&l.source_pins.contains(&original_pin)&&l.source_pins.contains(&choice_pin)){return Ok(None);}
 let Some(form)=roles.iter().find(|r|r.role=="exact-source-form")else{return Ok(None);};let Some(concept)=roles.iter().find(|r|r.role=="source-lexical-sense-candidate")else{return Ok(None);};if form.original_span!=Some(span)||!matches!(g.terms.get(&concept.term).map(|r|&r.term),Some(TermKind::Concept{namespace,identity})if namespace=="original-lexical-synset"&&Some(identity.as_str())==record["actualSelectedOriginalSense"].as_str()){return Ok(None);}
 let mut pins=Vec::new();for id in &node.source_pins{let Some(pin)=g.sources.get(id)else{return Ok(None);};if pin.modality==Modality::OwnerUtterance&&!contextual_owner_source(s,&pin.root){return Ok(None);}if let Some(lease)=ephemeral_elysium_context(s){let Some(generation)=s.evidence.source_packet_generation()else{return Ok(None);};if matches!(pin.modality,Modality::OwnerUtterance|Modality::Screen)&&!super::evidence::packet_source_allowed(lease,generation,&pin.root){return Ok(None);}}pins.push(pin.clone());}
 let actual=digest("control.meaning.owner-confirmed-original-lexical-scope",&json!([node_id,node,candidate_id,candidate,original_pin,choice_pin,pins,record["actualOriginalPredicateSpan"],record["actualOriginalSourceSha256"]]))?;
 Ok(Some((actual,pins)))
}
pub(super) fn frontier_choice_certificate(s:&Interaction,body:&Value,option:&Value)->Result<Option<Value>,String>{
 let Some((graph,_))=current(s)?else{return Ok(None);};let mut record=json!({"schema":"asterion.control.owner-confirmed-exact-source-sense-replay/1","actualOriginalSource":body["originalSource"],"actualOriginalSourceText":body["actualOriginalSourceText"],"actualOriginalSourceSha256":body["originalUtteranceSha256"],"actualOriginalSourceOriginOffset":body["actualOriginalSourceOriginOffset"],"actualOriginalSourceForm":body["actualOriginalSourceForm"],"actualOriginalPredicateSpan":body["sourceSpan"],"actualOriginalSourceLanguage":body["actualPromptLanguage"],"actualChoiceSource":s.source,"actualChoiceTextSha256":hash(&s.text),"actualSelectedOriginalSense":option["synset"],"actualConfirmedExpression":s.meaning["actualSelectedMeaningExpression"],"actualCandidateExpression":option["candidateExpression"],"actualOriginalChoiceExpression":body["choiceExpression"],"actualOriginalLexicalSource":option["actualOriginalSenseSource"],"actualProjectIdentity":project_identity(s),"actualRoleOccurrenceNotUniversalEquivalence":true,"externalEffectsAuthorized":false});
 let Some((identity,pins))=frontier_choice_identity(s,&graph,&record)?else{return Ok(None);};record["actualExactOwnerSourceChoiceGraphDigest"]=json!(identity);record["actualOriginalContextSenseSources"]=json!(pins.iter().filter(|p|matches!(p.modality,Modality::OwnerUtterance|Modality::Screen)).map(|p|&p.root).collect::<BTreeSet<_>>());Ok(Some(record))
}
pub(super) fn retain_frontier_choice_for_read(s:&mut Interaction,certificate:&Value)->Result<bool,String>{
 let Some((graph,_))=current(s)?else{return Ok(false);};let Some((identity,_))=frontier_choice_identity(s,&graph,certificate)?else{return Ok(false);};if certificate["actualExactOwnerSourceChoiceGraphDigest"]!=identity{return Ok(false);}
 let prior=&s.discourse[CONTEXT];let record=seal_context(s,json!({"schema":RETAINED_SCHEMA,"graph":graph,"lastOriginalOwnerSource":s.source,"lastSemanticTurnPosition":semantic_position(s),"actualKnowledgeRevisionAtObservation":s.knowledge.revision,"activeContextDeferredSources":prior["activeContextDeferredSources"],"activeContextDeferredTurnPositions":prior["activeContextDeferredTurnPositions"],"actualRetainedLexicalChoiceReadContinuationOnly":true,"externalEffectsAuthorized":false}))?;
 if !serialized_extent(&record).is_ok_and(|n|n<=graph_budget(s)){return Ok(false);}s.discourse[CONTEXT]=record;Ok(true)
}

/// The exact historical source-local owner choice can support the same
/// retained inquiry after an unrelated turn, but never a new lexical
/// assertion outside that original occurrence or the current lease.
pub(super) fn retained_frontier_choice_still_live(s:&Interaction,certificate:&Value)->bool{
 if certificate["schema"]!="asterion.control.owner-confirmed-exact-source-sense-replay/1"{return false;}let Some(graph)=retained(s).ok().flatten()else{return false;};frontier_choice_identity(s,&graph,certificate).ok().flatten().is_some_and(|(identity,_)|certificate["actualExactOwnerSourceChoiceGraphDigest"]==identity)
}
fn frontier_read_dependencies(s:&Interaction,certificate:&Value)->Result<Option<Vec<SourcePin>>,String>{
 if certificate["schema"]!="asterion.control.owner-confirmed-exact-source-sense-replay/1"||certificate["actualChoiceSource"]!=s.source||certificate["actualChoiceTextSha256"]!=hash(&s.text)||s.meaning["act"]!="query"{return Ok(None);}
 let Some(graph)=retained(s)?else{return Ok(None);};let Some((identity,pins))=frontier_choice_identity(s,&graph,certificate)?else{return Ok(None);};if certificate["actualExactOwnerSourceChoiceGraphDigest"]!=identity{return Ok(None);}
 let portfolio=&s.meaning["actualOriginalOwnerSenseReadPortfolioReplay"];let Some(compatible)=portfolio["actualCompatibleOriginalReadingsReplayed"].as_array()else{return Ok(None);};let Some(excluded)=portfolio["actualIndependentlyIncompatibleOriginalReadings"].as_array()else{return Ok(None);};if compatible.is_empty()||portfolio["actualCompleteOriginalSourcePortfolioCount"].as_u64()!=Some(compatible.len().saturating_add(excluded.len())as u64)||portfolio["actualAllRemainingOriginalReadingsAgree"]!=true||portfolio["actualOriginalOwnerSenseSelectionDidNotChooseArgumentOrQueryScope"]!=true||excluded.iter().any(|r|r["actualSourceConceptIndependentlyIncompatible"]!=true){return Ok(None);}
 let Some(rows)=s.meaning["roleEquivalenceTransfer"].as_array()else{return Ok(None);};let [mapping]=rows.as_slice()else{return Ok(None);};if mapping["actualOriginalConfirmedSensePortfolioReplayDigest"]!=digest("control.frontier.original-qualified-read-portfolio",portfolio)?||mapping["actualOriginalConfirmedConcept"]!=certificate["actualSelectedOriginalSense"]||mapping["actualExactOwnerSourceChoice"]!=*certificate{return Ok(None);}
 let current=super::atoms(&s.meaning)?;let Some(sense)=certificate["actualSelectedOriginalSense"].as_str()else{return Ok(None);};for row in compatible{
  let Some(index)=row["actualExactOriginalPredicateIndex"].as_u64().and_then(|i|usize::try_from(i).ok())else{return Ok(None);};let original=decode::<Vec<Atom>>(&row["actualOriginalCandidateAtoms"],"actual original lexical-selection query")?;let result=decode::<Vec<Atom>>(&row["actualCompleteResultingReadAtoms"],"actual selected original question result scope")?;
  if result!=current||original.len()!=result.len()||index>=original.len()||original.iter().zip(&result).enumerate().any(|(i,(a,b))|i!=index&&a!=b){return Ok(None);}let map=&row["actualOriginalQualifiedRoleMapping"];if map["originalAtom"]!=json!(original[index])||map["transformedAtom"]!=json!(result[index])||!dialogue::frontier_confirmed_read_mapping_live(s,&original[index],&result[index],sense,&map["mappingPath"])?{return Ok(None);}
 }
 Ok(Some(pins))
}

/// The same native semantic graph carries symbolic mathematical syntax,
/// bound-variable identity, requested operation and original domain scope.
/// Source language never replaces the exact mathematical AST with a guessed
/// scalar or unsupported interpreted world relation.
fn canonical_formal_intent(s:&Interaction,g:&mut MeaningGraph,sc:&ContextScope,owner:&str,intent:&Value)->Result<String,String>{
 let mut pins=BTreeSet::from([owner.into()]);let formula=&intent["actualOriginalFormula"];let original=intent["actualOriginalExpressionSource"].as_str().ok_or("E_SCOPE: original formal expression source")?;if original!=s.source{let Some(old)=retained(s)?else{return Err("E_SCOPE: previous original formal source missing".into());};let Some(pin)=old.sources.values().find(|p|p.root==original&&p.sha256.as_deref()==intent["actualOriginalExpressionSourceSha256"].as_str())else{return Err("E_SCOPE: previous original formal source identity changed".into());};pins.insert(g.add_source(pin.clone())?);}
 let mut local=sc.clone();local.mode=ScopeMode::Reported;local.original_source=Some(original.into());local.binding_scope=Some(digest("control.meaning.formal-variable-scope",&json!([original,intent["actualOriginalExpressionSourceSha256"],formula["actualSourceSyntaxTree"],intent["actualOriginalEquationScopes"],intent["variable"],intent["variables"],intent["eliminateVariables"]]))?);
 let mut components=BTreeMap::new();let mut roles=Vec::new();for name in intent["actualOriginalSystemVariables"].as_array().or_else(||formula["actualOriginalVariableOrder"].as_array()).into_iter().flatten().filter_map(Value::as_str){let id=g.add_term(&local,TermKind::Variable{name:name.into(),binder:local.binding_scope.clone().unwrap()})?;components.insert(name.into(),id.clone());roles.push(SourceRole{role:if intent["variable"]==name||intent["variables"].as_array().is_some_and(|r|r.iter().any(|v|v==name))||intent["eliminateVariables"].as_array().is_some_and(|r|r.iter().any(|v|v==name)){"bound-formal-calculation-variable".into()}else{"original-formal-symbol".into()},term:id,original_span:None,span_coordinate:"exact-original-formal-symbol-syntax-tree".into()});}
 let term=g.add_term(&local,TermKind::Structure{value:formula["actualSourceSyntaxTree"].clone(),components})?;roles.push(SourceRole{role:"actual-original-mathematical-expression".into(),term,original_span:decode(&formula["exactOriginalByteSpan"],"exact original mathematical expression span").ok(),span_coordinate:"exact-original-formal-source-local-byte-span".into()});
 if let Some(equations)=intent["actualOriginalEquationScopes"].as_array(){for equation in equations{let term=g.add_term(&local,TermKind::Structure{value:equation["actualSourceSyntaxTree"].clone(),components:BTreeMap::new()})?;roles.push(SourceRole{role:"actual-original-system-equation".into(),term,original_span:decode(&equation["exactOriginalByteSpan"],"exact system equation span").ok(),span_coordinate:"exact-original-formal-source-local-byte-span".into()});}}
 for (key,role)in [("actualOriginalFunctionDefinition","explicit-original-function-definition"),("actualOtherOriginalFormula","other-original-mathematical-expression"),("actualOriginalLimitPointScope","original-limit-point"),("actualOriginalIntegrationBoundScopes","original-integration-bound-scopes"),("domain","original-domain-scope"),("requestedRelation","original-relation-operator"),("eliminateVariables","original-requested-elimination-variables")]{let value=&intent[key];if !value.is_null(){let term=g.add_term(&local,TermKind::Literal{value:value.clone()})?;roles.push(SourceRole{role:role.into(),term,original_span:decode(&value["exactOriginalByteSpan"],"original formal subexpression byte span").ok(),span_coordinate:"exact-original-formal-scope".into()});}}
 let predicate=format!("native-formal:{}",intent["purpose"].as_str().unwrap_or("unresolved"));g.add_expression(&local,Expression::SourceRole{predicate,roles,original_scope_digest:digest("control.meaning.actual-native-formal-intent",intent)?},if intent["originalScopeFullySpecified"]==true{Qualification::NativeAdmittedMeaning}else{Qualification::Unresolved},pins)
}
/// A completed exact calculation retains its proof meaning as a distinct
/// result relation linked to the actual original mathematical operation.
fn add_formal_proof(s:&Interaction,g:&mut MeaningGraph,roots:&[String],owner:&str)->Result<(),String>{
 let result=&s.answers["actualNativeExactAlgebraProof"];if result["sourceRoot"]!=s.source||result["externalEffectsAuthorized"]!=false{return Ok(());}
 let Some(intent)=super::formal_discourse::validated_intent(s)?else{return Ok(());};
 let polynomial=result["schema"]=="asterion.control.exact-polynomial-system/1";
 if polynomial{
  let original=result["originalConstraints"].as_array().map(|rows|rows.iter().map(|r|json!({"left":r["left"],"right":r["right"]})).collect::<Vec<_>>());
  if result["complete"]!=true||result["constraintIdealEqualityVerified"]!=true||result["basisCertificatesVerified"]!=true||original.map(|r|json!(r))!=Some(intent["equations"].clone()){return Ok(());}
 }else if result["schema"]!="asterion.control.native-exact-symbolic-algebra/1"||result["exactArbitraryPrecisionRationalArithmetic"]!=true||result["originalDomainPreserved"]!=true||result["originalExpression"]!=intent["actualOriginalFormula"]["nativeFormalProjection"]{return Ok(());}
 let proof=digest("control.meaning.exact-formal-result-proof",result)?;let sc=scope(s,ScopeMode::Reported,&s.source,&proof,&s.language,s.time)?;
 let value=if polynomial{json!({"actualOriginalSystemScope":intent["actualOriginalEquationScopes"],"sourceProofDigest":proof,"constraintIdealEqualityVerified":true,"actualExactBasis":result["basis"].as_array().into_iter().flatten().map(|r|&r["expression"]).collect::<Vec<_>>(),"actualEliminationConstraints":result["eliminationConstraints"],"noSolutionEvenOverComplexNumbers":result["noSolutionEvenOverComplexNumbers"],"realFeasibilityEstablished":result["realFeasibilityEstablished"]})}
 else if result["result"].is_object(){result["result"].clone()}else if result["derivatives"].is_array(){result["derivatives"].clone()}else if result["realRootAnalysis"].is_object(){result["realRootAnalysis"].clone()}else if result["signAnalysis"].is_object(){result["signAnalysis"].clone()}else if result["limitAnalysis"].is_object(){result["limitAnalysis"].clone()}else if result["antiderivative"].is_object(){json!({"antiderivative":result["antiderivative"],"definiteIntegral":result["definiteIntegral"]})}else{json!({"identityHoldsOnCommonOriginalDomain":result["identityHoldsOnCommonOriginalDomain"],"commonOriginalNonzeroDomains":result["commonOriginalNonzeroDomains"]})};
 let term=g.add_term(&sc,TermKind::Structure{value,components:BTreeMap::new()})?;let id=expr(g,&sc,Expression::SourceRole{predicate:"native-exact-formal-proof-result".into(),roles:vec![SourceRole{role:"actualExactComputedMathematicalResult".into(),term,original_span:None,span_coordinate:"actual-native-proof-receipt".into()}],original_scope_digest:proof},Qualification::ProofBacked,owner)?;
 for root in roots{let mut pins=g.expressions[root].source_pins.clone();pins.insert(owner.into());g.require_source_dependencies(&id,&pins)?;g.link(root,&id,ContextLinkKind::DerivedFrom,pins)?;}Ok(())
}
