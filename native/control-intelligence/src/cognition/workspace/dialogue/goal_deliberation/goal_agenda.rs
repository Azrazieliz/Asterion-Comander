//! Source-grounded, revisable conversational intent graph. Independent goals
//! survive topic changes; each revised conjunction retains its own original
//! components. Observed progress is evidence, not execution permission.
use super::*;
#[path="goal_agenda/semantic_revision.rs"] mod semantic_revision;
#[path="goal_agenda/revision_frontier.rs"] mod revision_frontier;
#[path="goal_agenda/purpose_refinement.rs"] mod purpose_refinement;
#[path="goal_agenda/scope_projection.rs"] mod scope_projection;
pub(super) fn verified_goal_constraint_scope(s:&Interaction,m:&Value)->Result<Option<Value>,String>{scope_projection::verified(s,m)}
pub(super) fn begin_purpose_refinement(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{purpose_refinement::begin(s,grant,c)}
const CATALOG:&str="sourceGoalAgenda";
const SELECT:&str="pendingSourceGoalSelection";
const VERSION:&str="asterion.control.source-goal-agenda/1";
fn normalized(text:&str)->String{text.split_whitespace().map(|w|w.trim_matches(|c:char|!c.is_alphanumeric()).to_lowercase()).filter(|v|!v.is_empty()).collect::<Vec<_>>().join(" ")}
fn identity(r:&Value)->&Value{r.get("agendaIdentity").filter(|v|v.is_string()).unwrap_or(&r["agendaIdentitySource"])}
fn catalog(s:&Interaction)->&'static str{if live_scope(s){"sourceLiveGoalAgenda"}else{CATALOG}}
fn selection(s:&Interaction)->&'static str{if live_scope(s){"pendingLiveSourceGoalSelection"}else{SELECT}}
fn graph_field(s:&Interaction)->&'static str{if live_scope(s){"sourceLiveGoalAgendaGraph"}else{"sourceGoalAgendaGraph"}}
fn deferred_field(s:&Interaction)->&'static str{if live_scope(s){"sourceLiveGoalAgendaDeferredReferences"}else{"sourceGoalAgendaDeferredReferences"}}
fn registered(s:&Interaction,v:&Value)->bool{v.as_str().is_some_and(|source|goal_owner_source(s,source))}
fn live_record_current(s:&Interaction,r:&Value)->bool{!live_scope(s)||s.evidence.source_packet_lease().is_some_and(|lease|r["actualLiveGoalLease"]==lease&&r["actualLiveGoalProject"]==json!(super::super::super::meaning_context::project_identity(s)))}
fn goal_atoms(v:&Value)->Option<Vec<Atom>>{let atoms=decode::<Vec<Atom>>(v,"retained goal atoms").ok()?;(!atoms.is_empty()&&atoms.iter().all(|a|a.validate(true).is_ok())).then_some(atoms)}
fn component(source:&str,text:&str,atoms:&[Atom],evidence:Value,span:Value)->Value{json!({"source":source,"text":text,"atoms":atoms,"originalStructuralEvidence":evidence,"originalSourceByteSpan":span})}
fn exact_live_component(s:&Interaction,v:&Value)->bool{
 let Some(source)=v["source"].as_str()else{return false;};
 if registered_utterance(source){return true;}
 let Some(text)=v["text"].as_str()else{return false;};
 let Some((a,b))=v["originalSourceByteSpan"][0].as_u64().zip(v["originalSourceByteSpan"][1].as_u64())else{return false;};
 let exact=|raw:&str,origin:u64|a.checked_sub(origin).zip(b.checked_sub(origin)).and_then(|(a,b)|raw.get(a as usize..b as usize)).is_some_and(|slice|slice==text);
 if source==s.source{return exact(&s.text,s.source_text_origin_offset);}
 super::super::conversation_graph::entries(s).iter().any(|row|row["originalSource"]==source&&super::super::conversation_graph::live_row_current(s,row)&&row["originalText"].as_str().zip(row["originalUtteranceByteSpan"][0].as_u64()).is_some_and(|(raw,origin)|exact(raw,origin)))
}
fn valid_component(s:&Interaction,v:&Value)->bool{
 registered(s,&v["source"])&&exact_live_component(s,v)&&v["text"].as_str().is_some_and(|s|!s.is_empty())&&goal_atoms(&v["atoms"]).is_some()&&v["originalStructuralEvidence"].is_object()
}
fn collect_atoms(s:&Interaction,components:&[Value])->Option<Vec<Atom>>{
 let mut atoms=vec![];let mut keys=BTreeSet::new();
 for c in components{if !valid_component(s,c){return None;}for a in goal_atoms(&c["atoms"])?{
  if keys.insert(a.key()){atoms.push(a);}
 }}
 (!atoms.is_empty()).then_some(atoms)
}
pub(super) fn valid_record(s:&Interaction,r:&Value)->bool{
 if !live_record_current(s,r)||r["schema"]!=SCHEMA||r["agendaSchema"]!=VERSION||!registered(s,&r["goalSource"])||!registered(s,&r["agendaIdentitySource"])||r["externalEffectsAuthorized"]!=false{return false;}
 let Some(components)=r["goalComponents"].as_array().filter(|v|!v.is_empty())else{return false;};
 let Some(atoms)=collect_atoms(s,components)else{return false;};json!(atoms)==r["goals"]
}
pub(super) fn has_entries(s:&Interaction)->bool{!entries(s).is_empty()}
/// Exact read-only projection of an independently retained goal, not a
/// new action. Scope and source identity must both be currently valid.
pub(super) fn guarded_record(s:&Interaction,source:&str,id:&Value)->Option<Value>{
 let project=json!(super::super::super::meaning_context::project_identity(s));entries(s).into_iter().find(|r|r["goalSource"]==source&&identity(r)==id&&if live_scope(s){r["actualLiveGoalProject"]==project&&r["actualLiveGoalLease"]==json!(s.evidence.source_packet_lease())&&r["goalComponents"].as_array().is_some_and(|parts|parts.iter().all(|p|p["source"].as_str().is_some_and(|source|!registered_utterance(source)&&super::super::turn_synthesis::live_expression_source(s,source))))}else{r.get("actualOriginalProjectIdentity").map_or(project.is_null(),|p|p==&project)})
}

/// The common scene reasoner may inspect the exact current session's native
/// desired conditions. This is a read-only working projection, not a durable
/// shared-intent record, world-fact write or capability activation.
pub(super) fn live_projection(s:&Interaction)->Vec<Value>{
 if !live_scope(s){return vec![];}
 entries(s).into_iter().filter_map(|row|{
  let source=row["goalSource"].as_str()?.to_owned();let id=identity(&row).as_str()?.to_owned();
  let parts=row["goalComponents"].as_array()?;let text=parts.iter().map(|p|p["text"].as_str()).collect::<Option<Vec<_>>>()?.join(" + ");
  if text.is_empty(){return None;}
  let mut conditions=Vec::new();let mut seen=BTreeSet::new();
  for atom in goal_atoms(&row["goals"])?{if seen.insert((atom.key(),"desired-goal-condition")){conditions.push(json!({"atom":atom,"kind":"desired-goal-condition"}));}}
  for route in row["alternatives"].as_array().into_iter().flatten().filter(|v|v["sourceProofGraph"]["independentProofVerified"]==true){
   if let Some(atoms)=goal_atoms(&route["unobservedPrerequisites"]){for atom in atoms{if seen.insert((atom.key(),"provisional-route-prerequisite")){conditions.push(json!({"atom":atom,"kind":"provisional-route-prerequisite"}));}}}
  }
  let roots=parts.iter().filter_map(|p|p["source"].as_str()).chain(std::iter::once(source.as_str())).collect::<BTreeSet<_>>();
  if roots.iter().any(|r|registered_utterance(r)||!super::super::turn_synthesis::live_expression_source(s,r)){return None;}
  Some(json!({"kind":"goal","identity":id,"originalSource":source,"originalText":text,"originalTextSha256":asterion_store::persistence::hash(text.as_bytes()),"conditions":conditions,"liveOriginalGoalComponentSources":roots,"actualLiveGoalLease":row["actualLiveGoalLease"],"actualLiveGoalProject":row["actualLiveGoalProject"],"actualOriginalProjectIdentity":row["actualLiveGoalProject"],"originalSourceLanguage":row["originalLanguage"],"sourceRoots":roots,"actualCurrentPurpose":identity(&s.discourse[active_field(s)])==&json!(id),"actualOriginalRetainedGoalConstraintProjection":row["actualOriginalRetainedGoalConstraintProjection"],"actualOriginalGoalConstraintScopeUnresolved":row["actualOriginalGoalConstraintScopeUnresolved"],"actualSourceGoalPurposeClarificationProposals":valid_purpose_replies(s,&row),"actualVolatileSourceGoalProjectionOnly":true,"externalEffectsAuthorized":false}))
 }).collect()
}
fn entries(s:&Interaction)->Vec<Value>{
 let mut rows=s.discourse[catalog(s)].as_array().into_iter().flatten().filter(|r|valid_record(s,r)).cloned().collect::<Vec<_>>();
 // Import the previous single-goal form instead of losing already retained
 // original objectives on the first new-version conversation.
 let old=&s.discourse[active_field(s)];
 if !live_scope(s)&&rows.is_empty()&&old["schema"]==SCHEMA&&registered(s,&old["goalSource"]){
  if let Some(atoms)=goal_atoms(&old["goals"]){if let Some(raw)=old["originalGoalEvidence"]["sourceGoalText"].as_str().filter(|t|!t.is_empty()){
   let mut imported=old.clone();imported["agendaSchema"]=json!(VERSION);imported["agendaIdentitySource"]=old["goalSource"].clone();imported["goalComponents"]=json!([component(old["goalSource"].as_str().unwrap(),raw,&atoms,old["originalGoalEvidence"].clone(),json!([0,raw.len()]))]);
   if valid_record(s,&imported){rows.push(imported);}
  }}
 }
 rows
}
/// Discover actual reuse relationships between independently authored goals.
/// A shared argument is a contextual link only; a prerequisite relationship
/// is only shown when the earlier native proof route contains that condition.
fn graph(rows:&[Value])->Value{
 let mut relations=vec![];
 for i in 0..rows.len(){for j in i+1..rows.len(){
  let(Some(a),Some(b))=(goal_atoms(&rows[i]["goals"]),goal_atoms(&rows[j]["goals"]))else{continue;};
  let aa=a.iter().map(Atom::key).collect::<BTreeSet<_>>();let bb=b.iter().map(Atom::key).collect::<BTreeSet<_>>();
  let common=aa.intersection(&bb).cloned().collect::<Vec<_>>();
  if !common.is_empty(){relations.push(json!({"from":identity(&rows[i]),"to":identity(&rows[j]),"kind":"shared-goal-condition","conditionKeys":common}));}
  for (from,to,keys) in [(i,j,&aa),(j,i,&bb)]{
   let prerequisites=rows[to]["alternatives"].as_array().into_iter().flatten().filter(|v|v["sourceProofGraph"]["independentProofVerified"]==true).flat_map(|v|goal_atoms(&v["unobservedPrerequisites"]).unwrap_or_default()).map(|a|a.key()).collect::<BTreeSet<_>>();
   let linked=keys.intersection(&prerequisites).cloned().collect::<Vec<_>>();
   if !linked.is_empty(){relations.push(json!({"from":identity(&rows[from]),"to":identity(&rows[to]),"kind":"target-matches-prior-verified-route-prerequisite","conditionKeys":linked,"routeRevision":rows[to]["knowledgeRevision"],"actualActionDependencyEstablished":false}));}
  }
 }}
 json!({"schema":VERSION,"goals":rows.iter().map(identity).collect::<Vec<_>>(),"relations":relations,"worldFactsAsserted":false,"externalEffectsAuthorized":false})
}
fn write(s:&mut Interaction,rows:&[Value]){let graph_key=graph_field(s);let cat=catalog(s);if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[graph_key]=graph(rows);s.discourse[cat]=json!(rows);}
fn label(r:&Value)->String{r["goalComponents"].as_array().into_iter().flatten().filter_map(|c|c["text"].as_str()).collect::<Vec<_>>().join(" + ")}
fn meaning(goals:&[Atom],components:Vec<Value>,source:Value,identity:Value,revision:&str,from:Value)->Value{
 json!({"act":"goal-deliberation","composition":SCHEMA,"atoms":goals,"goalSource":source,"agendaIdentitySource":identity,"goalComponents":components,"originalGoalEvidence":{"schema":VERSION,"operation":revision,"originalComponents":components,"priorGoalSource":from,"actualGoalReadingPreserved":true},"planningIsReadOnly":true,"externalEffectsAuthorized":false,"worldFactsAsserted":false})
}
pub(super) fn new_meaning(s:&Interaction,goals:Vec<Atom>,mut evidence:Value)->Result<Value,String>{
 evidence["actualOriginalSourceLanguage"]=json!(if s.language=="auto"{"en"}else{s.language.as_str()});
 let text=s.text.trim();let start=s.text.find(text).unwrap_or(0);
 let span=json!([s.source_text_origin_offset.saturating_add(start as u64),s.source_text_origin_offset.saturating_add((start+text.len())as u64)]);let parts=vec![component(&s.source,text,&goals,evidence,span.clone())];
 let goals=collect_atoms(s,&parts).ok_or("E_GOAL_AGENDA: unsupported goal composition")?;let mut result=meaning(&goals,parts,json!(s.source),json!(s.source),"new-objective",Value::Null);result["agendaIdentity"]=json!(digest("control.source-goal-component-identity",&json!([s.source,span,goals]))?);scope_projection::apply(s,&mut result)?;Ok(result)
}
pub(super) fn revise_admitted(s:&mut Interaction,goals:&[Atom],evidence:Value,repair:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if repair["actualOriginalRevisionIntent"]!=true{return Ok(None);}
 let rows=entries(s);if rows.is_empty(){return Ok(None);}
 let text=s.text.trim();let offset=s.text.find(text).unwrap_or(0);let mut evidence=evidence;evidence["actualOriginalSourceLanguage"]=json!(if s.language=="auto"{"en"}else{s.language.as_str()});evidence["actualOriginalGoalRepairOperator"]=repair.clone();
 let new=component(&s.source,text,goals,evidence,json!([s.source_text_origin_offset.saturating_add(offset as u64),s.source_text_origin_offset.saturating_add((offset+text.len())as u64)]));
 let mut qualified=vec![];let mut explicitly_selectable=vec![];
 for r in &rows{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: current desired-goal revision".into());}
  if let Some(mut revised)=amend(s,r,new.clone(),"replace-objective",cancel){let proof=&revised["originalGoalEvidence"]["actualNativeGoalSemanticRevision"];
   if proof["actualOwnerRepairScopeTargetsOnlyIdentifiedRoles"]==true||proof["actualNoSemanticGoalChange"]==true{revised["originalGoalEvidence"]["actualSelectedPriorGoalByExactNativeRoleContinuity"]=json!(true);qualified.push((r,revised));}
   else if repair["actualExplicitCorrectionConcept"]==true&&proof["actualEntirePriorObjectiveWasOneCondition"]==true{revised["originalGoalEvidence"]["actualReplacementRequiresExplicitOriginalTargetChoice"]=json!(true);explicitly_selectable.push((r,revised));}
  }
 }
 if qualified.len()==1{revision_frontier::clear(s);return Ok(qualified.pop().map(|(_,meaning)|meaning));}
 // An actual explicit correction of a desired condition must not silently
 // create an independent, potentially contradictory objective on failure.
 // A weak discourse emphatic alone does not establish a correction when
 // no original goal role can be attached.
 if qualified.is_empty()&&repair["actualExplicitCorrectionConcept"]!=true{return Ok(None);}
 let alternatives=if qualified.is_empty(){explicitly_selectable}else{qualified};revision_frontier::offer(s,&new,&rows,&alternatives)?;Ok(Some(Value::Null))
}
pub(super) fn choose_revision(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{revision_frontier::choose(s,grant,cancel)}

fn valid_purpose_reply(s:&Interaction,r:&Value,reply:&Value)->bool{
 let Some(source)=reply["source"].as_str()else{return false;};let Some(text)=reply["actualOriginalReplyText"].as_str()else{return false;};let mut body=reply.clone();let Some(pin)=body.as_object_mut().and_then(|v|v.remove("digest"))else{return false;};
 reply["schema"]=="asterion.control.native-original-goal-purpose-owner-clarification/1"&&reply["actualOriginalGoalIdentity"]==*identity(r)&&reply["actualOriginalGoalSource"]==r["goalSource"]&&reply["actualPriorOriginalGoalComponentInventory"]==r["actualOriginalGoalPurposeCoverage"]["actualOriginalGoalComponentInventoryDigest"]&&reply["actualExistingGoalNotReplaced"]==true&&reply["externalEffectsAuthorized"]==false&&reply["actualOriginalReplySourceSha256"]==asterion_store::persistence::hash(text.as_bytes())&&goal_owner_source(s,source)&&source_roots(s,reply).is_disjoint(&s.evidence.current_scope_revoked_roots())&&digest("control.native-original-purpose-owner-clarification",&body).ok().is_some_and(|p|pin==p)&&if source==s.source{s.text==text}else{super::super::conversation_graph::entries(s).iter().any(|row|row["originalSource"]==source&&row["originalText"]==text&&(registered_utterance(source)||super::super::conversation_graph::live_row_current(s,row)))}
}
pub(super) fn verified_purpose_replies(s:&Interaction,r:&Value)->Vec<Value>{valid_purpose_replies(s,r)}
fn valid_purpose_replies(s:&Interaction,r:&Value)->Vec<Value>{r["actualSourceGoalPurposeClarificationProposals"].as_array().into_iter().flatten().filter(|v|valid_purpose_reply(s,r,v)).cloned().collect()}
fn remember_purpose_refinement(s:&mut Interaction,record:&Value,reply:&Value)->bool{
 if !valid_record(s,record)||!valid_purpose_reply(s,record,reply){return false;}let mut active=record.clone();let mut proposals=valid_purpose_replies(s,record);if proposals.iter().any(|r|r["digest"]==reply["digest"]){return true;}proposals.push(reply.clone());let memory=if s.meaning_memory_grant>0{s.meaning_memory_grant}else{64<<20};if crate::cognition::workspace::serialized_extent(&proposals).unwrap_or(u64::MAX).saturating_mul(4)>memory/8{return false;}
 active["actualSourceGoalPurposeClarificationProposals"]=json!(proposals);active["sourceRoots"]=json!(source_roots(s,&active));let mut rows=entries(s);let Some(i)=rows.iter().position(|r|identity(r)==identity(record)&&r["goalComponents"]==record["goalComponents"])else{return false;};rows[i]=active.clone();write(s,&rows);let field=active_field(s);s.discourse[field]=active;true
}
fn replay(s:&Interaction,r:&Value)->Option<Value>{
 let components=r["goalComponents"].as_array()?.clone();let goals=collect_atoms(s,&components)?;
 let mut result=meaning(&goals,components,r["goalSource"].clone(),r["agendaIdentitySource"].clone(),"reconsider-existing-objective",r["goalSource"].clone());result["agendaIdentity"]=identity(r).clone();result["originalGoalEvidence"]=r["originalGoalEvidence"].clone();result["actualReadOnlyOriginalGoalReconsideration"]=json!(true);result["actualSourceGoalPurposeClarificationProposals"]=json!(valid_purpose_replies(s,r));scope_projection::apply(s,&mut result).ok()?;Some(result)
}
fn selected(s:&Interaction,rows:&[Value])->Option<Value>{
 let active=&s.discourse[active_field(s)];
 rows.iter().find(|r|identity(r)==identity(active)).cloned().or_else(||(rows.len()==1).then(||rows[0].clone()))
}
fn offer(s:&mut Interaction,rows:&[Value],operation:&str,followup:Option<Value>)->Value{
 let selection_key=selection(s);s.discourse[selection_key]=json!({"source":s.source,"identities":rows.iter().map(identity).collect::<Vec<_>>(),"operation":operation,"newComponent":followup});
 s.responses.push(json!({"text":format!("Which objective do you mean?\n{}",rows.iter().enumerate().map(|(i,r)|format!("{}. {}",i+1,label(r))).collect::<Vec<_>>().join("\n")),"state":"clarification"}));
 reject(s,"source-goal-selection",json!({"options":rows.iter().map(label).collect::<Vec<_>>(),"goalSelectionNotAssumed":true}));Value::Null
}
fn amend(s:&Interaction,r:&Value,new:Value,operation:&str,cancel:&AtomicBool)->Option<Value>{
 if !valid_component(s,&new){return None;}let source=new["source"].clone();
 let (parts,revision)=if operation=="extend-objective"{let mut parts=r["goalComponents"].as_array()?.clone();parts.push(new);(parts,Value::Null)}else{semantic_revision::replace(s,r,new,cancel)?};
 let goals=collect_atoms(s,&parts)?;
 if goals.iter().any(|a|goals.contains(&a.opposite())){return None;}
 let changed=revision.is_object()&&revision["actualNoSemanticGoalChange"]!=true;
 let operation=if changed{"replace-selected-goal-conditions"}else if revision["actualNoSemanticGoalChange"]==true{"reaffirm-existing-objective"}else{operation};
 let goal_source=if revision["actualNoSemanticGoalChange"]==true{r["goalSource"].clone()}else{source.clone()};
 let mut result=meaning(&goals,parts,goal_source,r["agendaIdentitySource"].clone(),operation,r["goalSource"].clone());result["agendaIdentity"]=identity(r).clone();
 if revision.is_object(){
  result["originalGoalEvidence"]["actualNativeGoalSemanticRevision"]=revision;
  result["originalGoalEvidence"]["actualPriorGoalRevisionSnapshot"]=json!({"actualOriginalPriorGoalSource":r["goalSource"],"actualOriginalPriorAgendaIdentitySource":r["agendaIdentitySource"],"actualOriginalPriorAgendaIdentity":identity(r),"actualOriginalPriorGoalComponents":r["goalComponents"],"actualOriginalPriorGoalEvidence":r["originalGoalEvidence"],"actualOriginalPriorGoalAtoms":r["goals"]});
  result["originalGoalEvidence"]["actualExplicitGoalRevisionSource"]=source.clone();result["originalGoalEvidence"]["actualOwnerRevisionSelectionSource"]=json!(s.source);
  result["originalGoalEvidence"]["sourceRoots"]=json!(r["goalComponents"].as_array().into_iter().flatten().filter_map(|v|v["source"].as_str()).chain(std::iter::once(s.source.as_str())).collect::<BTreeSet<_>>());
 }
 scope_projection::apply(s,&mut result).ok()?;Some(result)
}
fn amendment(s:&mut Interaction,r:&Value,new:Value,op:&str,cancel:&AtomicBool)->Value{
 if let Some(m)=amend(s,r,new,op,cancel){return m;}
 reject(s,"goal-constraint-conflict",json!({"detail":"The owner replacement does not identify a unique source-grounded prior goal role, or the goals conflict.","existingGoalRetained":true,"actualOriginalExistingGoalConditions":r["goals"]}));
 let text=match s.language.as_str(){"fr"=>"J’ai conservé les autres conditions de cet objectif. Quelle condition précise souhaitez-vous remplacer ?","de"=>"Ich habe die übrigen Bedingungen beibehalten. Welche konkrete Bedingung möchtest du ersetzen?","ja"=>"既存の目標条件は保持しています。どの条件を置き換えるか指定してください。",_=>"I've kept the other conditions of that objective. Which specific condition do you want to replace?"};
 s.responses.push(json!({"text":text}));Value::Null
}
/// For an explicit goal continuation, pronouns and ordinal references belong
/// to the earlier goal's source mentions, not an unrelated preceding topic.
/// Only the interpretive view is changed, and the original source roots are
/// attached to the new component. Goals are never installed as facts.
fn continuation_reading(s:&mut Interaction,r:Option<&Value>,clause:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<(Vec<Atom>,Value)>,String>{
 let Some(r)=r else{return parse_text(s,clause,grant,cancel);};
 let referential=normalized(clause).split_whitespace().any(|w|matches!(w,"it"|"they"|"this"|"that"|"those"|"them"|"he"|"she"|"him"|"her"|"former"|"latter"));
 if !referential{return parse_text(s,clause,grant,cancel);}
 let mut saved=vec![];
 if let Some(d)=s.discourse.as_object_mut(){
  for(k,v)in [("focus",r["goals"].clone()),("source",r["goalSource"].clone()),("meaning",json!({"atoms":r["goals"]})),("groundedDiscourseHistory",json!([])),("namedReferences",json!({})),("independentFocus",json!(false))]{saved.push((k,d.insert(k.to_owned(),v)));}
 }
 let result=parse_text(s,clause,grant,cancel);
 if let Some(d)=s.discourse.as_object_mut(){for(k,v)in saved{if let Some(v)=v{d.insert(k.into(),v);}else{d.remove(k);}}}
 result.map(|reading|reading.map(|(atoms,mut evidence)|{
  evidence["goalContextReferenceSources"]=json!(r["goalComponents"].as_array().into_iter().flatten().filter_map(|v|v["source"].as_str()).collect::<Vec<_>>());
  let mut roots=source_roots(s,&r["originalGoalEvidence"]);roots.extend(r["goalComponents"].as_array().into_iter().flatten().filter_map(|v|v["source"].as_str()).map(str::to_owned));evidence["sourceRoots"]=json!(roots);
  evidence["originalGoalReferenceContextUsed"]=json!(true);
  (atoms,evidence)
 }))
}
pub(super) fn select(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let rows=entries(s);if rows.is_empty(){return Ok(None);}
 let raw=s.text.trim().to_owned();let lower=raw.to_lowercase();let text=normalized(&raw);
 if let Some(pending)=s.discourse.get(selection(s)).filter(|p|registered(s,&p["source"])).cloned(){
  let options=pending["identities"].as_array().into_iter().flatten().filter_map(|id|rows.iter().find(|r|identity(r)==id).cloned()).collect::<Vec<_>>();
  let ordinal=text.strip_prefix("option ").unwrap_or(&text).parse::<usize>().ok().and_then(|n|n.checked_sub(1)).or_else(||match text.as_str(){"first"|"the first one"=>Some(0),"second"|"the second one"=>Some(1),"third"|"the third one"=>Some(2),_=>None});
  let chosen=ordinal.and_then(|i|options.get(i)).or_else(||options.iter().find(|r|normalized(&label(r))==text));
  if let Some(r)=chosen{
   let selection_key=selection(s);s.discourse.as_object_mut().map(|d|d.remove(selection_key));
   return Ok(Some(if pending["operation"]=="reconsider-existing-objective"{replay(s,r).unwrap_or_default()}else{amendment(s,r,pending["newComponent"].clone(),pending["operation"].as_str().unwrap_or_default(),cancel)}));
  }
 }
 let reference=["return to the goal ","return to the objective ","revisit the goal ","what remains for ","what is still required for "].iter().find_map(|p|text.strip_prefix(p));
 if let Some(reference)=reference{
  let matches=rows.iter().filter(|r|normalized(&label(r))==reference||r["goalComponents"].as_array().into_iter().flatten().any(|v|normalized(v["text"].as_str().unwrap_or_default())==reference)).cloned().collect::<Vec<_>>();
  if matches.len()==1{return Ok(replay(s,&matches[0]));}
  if matches.len()>1{return Ok(Some(offer(s,&matches,"reconsider-existing-objective",None)));}
 }
 let follow=matches!(text.as_str(),"what remains to achieve that"|"what would be the next step"|"what is still required"|"how can we achieve that now"|"what remains to be done"|"what is left");
 if follow{
  if let Some(r)=selected(s,&rows){return Ok(replay(s,&r));}
  return Ok(Some(offer(s,&rows,"reconsider-existing-objective",None)));
 }
 // Add and replace operate on independently parsed original utterance
 // spans, never stringify earlier atoms as synthetic training examples.
 let revision=[("also, ","extend-objective"),("additionally, ","extend-objective"),("in addition, ","extend-objective"),("instead, ","replace-objective"),("rather, ","replace-objective")].iter().find_map(|(prefix,op)|lower.strip_prefix(prefix).map(|_|(*prefix,*op)));
 if let Some((prefix,op))=revision{
  let Some(clause)=raw.get(prefix.len()..).map(str::trim)else{return Ok(None);};
  let active=selected(s,&rows);
  let Some((atoms,mut evidence))=continuation_reading(s,active.as_ref(),clause,grant,cancel)?else{
   reject(s,"goal-continuation-reference",json!({"detail":"The new goal clause does not yet have a unique source-grounded interpretation.","priorObjectiveRetained":true}));
   s.responses.push(json!({"text":"I kept the existing objective. Please identify the subject and condition you want to add or replace so I do not attach the request to the wrong entity."}));
   return Ok(Some(Value::Null));
  };
  let start=s.text.find(&raw).unwrap_or(0)+raw.find(clause).unwrap_or(prefix.len());
  if op=="replace-objective"{let language=if s.language=="auto"{"en"}else{s.language.as_str()};let marker=super::super::cross_context_correction::factorized_marker(s,language,grant,cancel)?.unwrap_or_else(||json!({"actualOriginalOwnerDelimitedRevisionMarker":prefix,"originalMarkerSpan":[0,prefix.len()],"actualOriginalSourceRevisionScope":true}));evidence["actualOriginalGoalRepairOperator"]=marker;}
  evidence["actualOriginalSourceLanguage"]=json!(if s.language=="auto"{"en"}else{s.language.as_str()});
  let new=component(&s.source,clause,&atoms,evidence,json!([s.source_text_origin_offset.saturating_add(start as u64),s.source_text_origin_offset.saturating_add((start+clause.len())as u64)]));
  if let Some(r)=active{return Ok(Some(amendment(s,&r,new,op,cancel)));}
  return Ok(Some(offer(s,&rows,op,Some(new))));
 }
 Ok(None)
}
/// Retain all independent intents; revisions replace just their own lineage.
pub(super) fn retain_finished(s:&mut Interaction,record:&mut Value){
 record["agendaSchema"]=json!(VERSION);record["agendaIdentitySource"]=s.meaning["agendaIdentitySource"].clone();record["agendaIdentity"]=identity(&s.meaning).clone();record["goalComponents"]=s.meaning["goalComponents"].clone();for key in ["actualOriginalRetainedGoalConstraintProjection","actualOriginalGoalConstraintScopeUnresolved","orderedMilestoneChains","orderedMilestones","sourceProtectedInvariants"]{if let Some(v)=s.meaning.get(key){record[key]=v.clone();}}
 // A goal revision does not relabel an unpinned predecessor as a new
 // project-local source. A fresh exact source or an already scoped goal
 // lineage supplies the project binding.
 let project=json!(super::super::super::meaning_context::project_identity(s));let prior=entries(s).into_iter().find(|r|identity(r)==identity(record));if live_scope(s)||record["agendaIdentitySource"]==s.source&&record["goalComponents"].as_array().is_some_and(|parts|parts.iter().all(|p|p["source"]==s.source))||prior.as_ref().is_some_and(|r|r.get("actualOriginalProjectIdentity")==Some(&project)){record["actualOriginalProjectIdentity"]=project;}

 if live_scope(s){record["actualLiveGoalLease"]=json!(s.evidence.source_packet_lease());record["actualLiveGoalProject"]=json!(super::super::super::meaning_context::project_identity(s));}
 if !valid_record(s,record){return;}
 let purpose=super::super::intent_context::current_native_goal_purpose(s,record);record["actualOriginalGoalPurposeCoverage"]=purpose;
 if let Some(prior)=prior.as_ref().filter(|r|r["goalComponents"]==record["goalComponents"]){record["actualSourceGoalPurposeClarificationProposals"]=json!(valid_purpose_replies(s,prior));}
 let mut rows=entries(s);rows.retain(|r|identity(r)!=identity(record));rows.insert(0,record.clone());
 let memory=if s.meaning_memory_grant>0{s.meaning_memory_grant}else{64<<20};
 let old_extent=crate::cognition::workspace::serialized_extent(&s.discourse[catalog(s)]).unwrap_or(0).saturating_mul(4);
 let resident=crate::cognition::workspace::serialized_extent(s).unwrap_or(memory).saturating_mul(4).saturating_sub(old_extent);
 let budget=memory.saturating_sub(resident).max(old_extent).saturating_div(4);
 let mut kept=vec![];let mut deferred=vec![];let mut used=0u64;
 for (i,mut row) in rows.into_iter().enumerate(){let mut size=crate::cognition::workspace::serialized_extent(&row).unwrap_or(u64::MAX);
  if i>0&&used.saturating_add(size)>budget{if let Some(m)=row.as_object_mut(){for key in ["currentGoalEvidence","alternatives","transitionPlan","independentSymbolicVerification","initialEvidence","observedGoalProgress"]{m.remove(key);}}row["state"]=json!("source-goal-retained-recompute-proof");row["sourceRoots"]=json!(source_roots(s,&row));size=crate::cognition::workspace::serialized_extent(&row).unwrap_or(u64::MAX);}
  if i==0||used.saturating_add(size)<=budget{kept.push(row);used=used.saturating_add(size);}else{deferred.push(json!({"agendaIdentity":identity(&row),"originalGoalSource":row["goalSource"],"sourceRoots":source_roots(s,&row),"actualFiniteHostMemoryDeferredObjectiveIndex":true}));}
 }
 write(s,&kept);let deferred_key=deferred_field(s);s.discourse[deferred_key]=json!(deferred);
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{
 let mut roots=BTreeSet::new();for r in entries(s){roots.extend(source_roots(s,&r));if let Some(id)=r["agendaIdentitySource"].as_str(){roots.insert(id.to_owned());}}
 if let Some(id)=s.discourse[selection(s)]["source"].as_str().filter(|v|goal_owner_source(s,v)){roots.insert(id.to_owned());}
 roots.extend(revision_frontier::roots(s));
 roots
}
fn recover_prior_revision(s:&Interaction,mut record:Value,removed:&BTreeSet<String>)->Option<Value>{
 let mut visited=BTreeSet::new();
 loop{
  let evidence=&record["originalGoalEvidence"];
  if source_roots(s,evidence).is_disjoint(removed)&&record["goalComponents"].as_array().is_some_and(|parts|parts.iter().all(|p|source_roots(s,p).is_disjoint(removed))){return Some(record);}
  let correction=evidence["actualExplicitGoalRevisionSource"].as_str()?;let selection=evidence["actualOwnerRevisionSelectionSource"].as_str();if !removed.contains(correction)&&!selection.is_some_and(|id|removed.contains(id))||!visited.insert(correction.to_owned()){return None;}
  let original=evidence["actualPriorGoalRevisionSnapshot"].clone();let parts=original["actualOriginalPriorGoalComponents"].as_array()?.clone();let goals=collect_atoms(s,&parts)?;if json!(goals)!=original["actualOriginalPriorGoalAtoms"]{return None;}
  record["goalSource"]=original["actualOriginalPriorGoalSource"].clone();record["agendaIdentitySource"]=original["actualOriginalPriorAgendaIdentitySource"].clone();record["agendaIdentity"]=original["actualOriginalPriorAgendaIdentity"].clone();record["goalComponents"]=json!(parts);record["goals"]=json!(goals);record["originalGoalEvidence"]=original["actualOriginalPriorGoalEvidence"].clone();record["state"]=json!("recompute-after-source-retraction");record["actualWithdrawnGoalCorrectionRestoredPriorObjective"]=json!(true);
  if let Some(m)=record.as_object_mut(){for k in ["currentGoalEvidence","alternatives","transitionPlan","independentSymbolicVerification","initialEvidence","sourceRoots","observedGoalProgress"]{m.remove(k);}}
 }
}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let mut rows=vec![];
 for original in entries(s){if let Some(mut r)=recover_prior_revision(s,original,removed){
   r["actualSourceGoalPurposeClarificationProposals"]=json!(valid_purpose_replies(s,&r).into_iter().filter(|v|source_roots(s,v).is_disjoint(removed)).collect::<Vec<_>>());
   if !source_roots(s,&r).is_disjoint(removed){
    r["state"]=json!("recompute-after-source-retraction");r["derivedRoutesInvalidated"]=json!(true);
    if let Some(m)=r.as_object_mut(){for k in ["currentGoalEvidence","alternatives","transitionPlan","independentSymbolicVerification","initialEvidence","sourceRoots","observedGoalProgress"]{m.remove(k);}}
   }
   if r["agendaIdentitySource"].as_str().is_some_and(|id|removed.contains(id)){
    r["agendaIdentitySource"]=r["goalSource"].clone();r["agendaIdentity"]=r["goalSource"].clone();
    if let Some(o)=r["originalGoalEvidence"].as_object_mut(){o.remove("priorGoalSource");}
   }
   if valid_record(s,&r){if let Some(atoms)=goal_atoms(&r["goals"]){let mut m=meaning(&atoms,r["goalComponents"].as_array().cloned().unwrap_or_default(),r["goalSource"].clone(),r["agendaIdentitySource"].clone(),"reconsider-after-source-retraction",Value::Null);m["originalGoalEvidence"]=r["originalGoalEvidence"].clone();let verified=scope_projection::apply(s,&mut m).is_ok()&&source_roots(s,&m["actualOriginalRetainedGoalConstraintProjection"]).is_disjoint(removed);for key in ["actualOriginalRetainedGoalConstraintProjection","actualOriginalGoalConstraintScopeUnresolved","orderedMilestoneChains","orderedMilestones","sourceProtectedInvariants","actualOriginalGoalPurposeCoverage"]{r.as_object_mut().map(|v|v.remove(key));if verified{if let Some(value)=m.get(key){r[key]=value.clone();}}}if !verified{r["actualOriginalGoalConstraintScopeUnresolved"]=json!(true);}let purpose=super::super::intent_context::current_native_goal_purpose(s,&r);if source_roots(s,&purpose).is_disjoint(removed){r["actualOriginalGoalPurposeCoverage"]=purpose;}rows.push(r);}}
  }
 }
 let active=identity(&s.discourse[active_field(s)]).as_str().or(s.discourse[active_field(s)]["goalSource"].as_str());
 let focus=rows.iter().find(|r|identity(r).as_str()==active).cloned().unwrap_or_default();
 let mut result=json!({(catalog(s)):rows,(active_field(s)):focus,(graph_field(s)):graph(&rows)});if let Some(frontier)=revision_frontier::surviving(s,removed){result[revision_frontier::field(s)]=frontier;}result
}
fn predicate(a:&Atom)->(String,usize){(a.predicate.clone(),a.arguments.len())}
fn affected(s:&Interaction)->BTreeSet<(String,usize)>{
 super::super::intent_context::changed(s)
}
fn status_snapshot(record:&Value)->BTreeMap<String,String>{
 let mut out=BTreeMap::new();
 for row in record["currentGoalEvidence"].as_array().into_iter().flatten(){
  if let(Ok(a),Some(status))=(decode::<Atom>(&row["goal"],"goal status"),row["proof"]["status"].as_str()){out.insert(a.key(),status.to_owned());}
 }
 for route in record["alternatives"].as_array().into_iter().flatten(){
  for atom in route["unobservedPrerequisites"].as_array().into_iter().flatten(){
   if let Ok(a)=decode::<Atom>(atom,"prior route condition"){out.entry(a.key()).or_insert_with(||"unknown".into());}
  }
 }
 for row in record["observedGoalProgress"]["conditions"].as_array().into_iter().flatten(){
  if let(Ok(a),Some(status))=(decode::<Atom>(&row["atom"],"goal condition"),row["proof"]["status"].as_str()){out.insert(a.key(),status.to_owned());}
 }
 out
}
/// Only completed, attributed world-evidence turns can revise observed goal
/// progress. Recheck the relevant existing obligations and prerequisite
/// route conditions, sharing a strict scan budget. Never trigger execution
/// or silently count missing evidence as false.
pub(super) fn observe(s:&mut Interaction,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if s.phase!="done"||!s.knowledge.complete()||!matches!(s.meaning["act"].as_str(),Some("assert"|"rule"))||!registered_utterance(&s.source){return Ok(());}
 let changed=affected(s);if changed.is_empty(){return Ok(());}
 let mut rows=entries(s);let mut updates=vec![];let mut remaining=budget;let scan=s.knowledge.beliefs.len().max(1) as u64;
 for r in &mut rows{
  if remaining<scan||updates.len()>=2||cancel.load(Ordering::Acquire){break;}
  let Some(targets)=goal_atoms(&r["goals"])else{continue;};
  let target_keys=targets.iter().map(Atom::key).collect::<BTreeSet<_>>();
  let mut conditions=targets.clone();let mut seen=target_keys.clone();
  for route in r["alternatives"].as_array().into_iter().flatten().take(6){
   if let Some(atoms)=goal_atoms(&route["unobservedPrerequisites"]){for a in atoms{if seen.insert(a.key())&&conditions.len()<32{conditions.push(a);}}}
  }
  if conditions.iter().all(|a|!changed.contains(&predicate(a))){continue;}
  let before=status_snapshot(r);
  let required=scan.saturating_mul(conditions.len()as u64);
  if required>remaining{continue;}
  let mut fresh=vec![];let mut modifications=vec![];
  for a in conditions{
   if cancel.load(Ordering::Acquire){return Ok(());}
   let proof=s.knowledge.query(&a,s.time)?;remaining=remaining.saturating_sub(scan);
   let status=proof["status"].as_str().unwrap_or("unknown");
   let prior=before.get(&a.key()).map(String::as_str).unwrap_or("unknown");
   let kind=if target_keys.contains(&a.key()){"objective-condition"}else{"prior-route-prerequisite"};
   if prior!=status{
    modifications.push(json!({"atom":a,"kind":kind,"previousStatus":prior,"currentStatus":status}));
   }
   fresh.push(json!({"atom":a,"kind":kind,"proof":proof}));
  }
  if modifications.is_empty(){continue;}
  let established=fresh.iter().filter(|v|v["kind"]=="objective-condition"&&v["proof"]["status"]=="supported").count();
  let total=targets.len();
  let mut response=format!("That changes the evidence for your earlier objective, “{}”. {established} of {total} goal conditions are now supported.",label(r));
  if established==total{response.push_str(" All of its stated conditions are supported by the current record; this is not evidence that I performed an action.");}
  else if modifications.iter().any(|v|matches!(v["currentStatus"].as_str(),Some("refuted"|"inconsistent"))){response.push_str(" Some conditions now have contrary or conflicting evidence. The previous route should be reconsidered.");}
  else if modifications.iter().any(|v|v["kind"]=="prior-route-prerequisite"&&v["currentStatus"]=="supported"){response.push_str(" A previously missing route prerequisite now has support. The route itself still needs fresh deliberation.");}
  let progress=json!({"schema":"asterion.control.source-goal-progress/1","agendaIdentitySource":r["agendaIdentitySource"],"agendaIdentity":identity(r),"goalSource":r["goalSource"],"newEvidenceSource":s.source,"knowledgeRevision":s.knowledge.revision,"conditions":fresh,"changedConditions":modifications,"establishedGoalConditions":established,"totalGoalConditions":total,"routeRequiresFreshDeliberation":established!=total,"proofQueryPerformed":true,"externalEffectsAuthorized":false,"actualExecutionPerformed":false,"worldFactsAsserted":false});
  if serde_json::to_vec(&progress).is_ok_and(|v|v.len()<=96<<10){
   let mut amended=r.clone();amended["observedGoalProgress"]=progress.clone();
   amended["sourceRoots"]=json!(source_roots(s,&amended));
   if valid_record(s,&amended){*r=amended;updates.push(progress);s.responses.push(json!({"text":response,"basis":"source-goal-progress-observation"}));}
  }
 }
 if !updates.is_empty(){
  let active_key=active_field(s);let active=identity(&s.discourse[active_key]).clone();
  if let Some(r)=rows.iter().find(|r|identity(r)==&active){s.discourse[active_key]=r.clone();}
  write(s,&rows);s.answers["goalAgendaUpdates"]=json!(updates);
 }
 if remaining<budget{experience(s,"language.reassess-conversational-goals",budget.saturating_sub(remaining),Some(true),Value::Null);}
 Ok(())
}

pub(super) fn resume_identity(s:&Interaction,identity:&str)->Option<Value>{let r=entries(s).into_iter().find(|r|self::identity(r).as_str()==Some(identity))?;replay(s,&r)}
