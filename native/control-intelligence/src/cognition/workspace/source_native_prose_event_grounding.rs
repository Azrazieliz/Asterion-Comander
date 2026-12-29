//! Complete selected original prose frames enter the ordinary conditional
//! scene reasoner as intact signed propositions. Role mention identity is
//! exact selected source occurrence identity, not assumed world identity.
//! An independently grounded cross-media role recurrence can carry the
//! whole frame into a target interpretation, never a partial binary fact.
use super::*;
use super::source_native_spatiotemporal_mechanism::{Grounding,Premise};

#[derive(Clone)]struct Role{role:String,original:String,negative:bool,occurrence:String,relation:String,refs:Vec<SourceRef>,witness:Value}
struct Frame{event:String,scope:Scope,root:String,predicate:String,negative:bool,original:String,roles:Vec<Role>,refs:Vec<SourceRef>,statement:SourceRef}
fn norm(t:&str)->String{t.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn proof(mut refs:Vec<SourceRef>)->Vec<SourceRef>{refs.sort();refs.dedup();refs}
fn span_ref(o:&Occurrence,a:&Value,w:&Value)->Option<SourceRef>{
 let Scope::Artifact{root,pin,..}=&o.scope else{return None};let digest=a["actualSelectedSourceScopeDigest"].as_str()?;
 let span:[u64;2]=serde_json::from_value(w["actualOriginalByteSpan"].clone()).ok()?;let fragment=w["actualOriginalSourceFragmentSha256"].as_str()?;
 if span[0]>=span[1]||a["actualExactSelectedOriginalArtifactSha256"].as_str()!=Some(pin.as_str())||root!=&o.source_root{return None;}
 Some(SourceRef::SelectedArtifactSpan{source_root:root.clone(),source_artifact_sha256:pin.clone(),source_byte_span_digest:fragment.into(),source_byte_span:span,source_selected_scope_digest:digest.into()})
}
fn original_span(r:&SourceRef)->Option<[u64;2]>{match r{SourceRef::SelectedArtifactSpan{source_byte_span,..}=>Some(*source_byte_span),_=>None}}
fn matches_relative(clause:&SourceRef,span:&SourceRef,relative:&Value)->bool{
 let Some([a,b])=original_span(clause)else{return false};let Some([lo,hi])=original_span(span)else{return false};
 let(Some(x),Some(y))=(relative[0].as_u64(),relative[1].as_u64())else{return false};x<y&&lo>=a&&hi<=b&&a.checked_add(x)==Some(lo)&&a.checked_add(y)==Some(hi)
}
fn frame(scene:&Scene,o:&Occurrence,adj:&[&Relation])->Option<Frame>{
 let attributes=o.source_attributes.iter().filter(|a|a["actualOriginalNativeMultiRoleSourceFrameCoverageEstablished"]==true&&a["actualSourcePredicationNotEstablishedAsLogicalOrWorldEvent"]==true&&a["actualOriginalCompleteNativeSourceEventAtoms"].is_array()).collect::<Vec<_>>();
 let first=*attributes.first()?;if attributes.iter().any(|a|a["actualOriginalCompleteNativeSourceEventAtoms"]!=first["actualOriginalCompleteNativeSourceEventAtoms"]||a["actualSourceAttributionClauseWitness"]!=first["actualSourceAttributionClauseWitness"]){return None;}
 let predicate_ref=span_ref(o,first,&first["actualSourceByteSpanWitness"])?;let statement=span_ref(o,first,&first["actualSourceAttributionClauseWitness"])?;if !o.source_facts.contains(&predicate_ref){return None;}
 let [pa,pb]=original_span(&predicate_ref)?;let [sa,sb]=original_span(&statement)?;if pa<sa||pb>sb{return None;}
 let atoms=serde_json::from_value::<Vec<Atom>>(first["actualOriginalCompleteNativeSourceEventAtoms"].clone()).ok()?;if atoms.iter().any(|a|a.validate(true).is_err()){return None;}
 let events=atoms.iter().filter(|a|a.predicate=="event_relation"&&a.arguments.len()==2).collect::<Vec<_>>();let [e]=events.as_slice()else{return None};let original=e.arguments[0].as_str()?.to_owned();let predicate=e.arguments[1].as_str()?.to_owned();
 let expected=atoms.iter().filter(|a|a.predicate=="event_argument"&&a.arguments.len()==3&&a.arguments[0].as_str()==Some(original.as_str())).map(|a|Some((a.arguments[1].as_str()?.to_owned(),a.arguments[2].as_str()?.to_owned(),a.negative))).collect::<Option<Vec<_>>>()?;
 if expected.len()<2||atoms.len()!=expected.len()+1{return None;}
 let mut roles=Vec::new();let mut refs=o.source_facts.clone();let mut seen=BTreeSet::new();
 for r in adj{if r.source_relation!="source-attributed-native-prose-event_role"||r.status!=Status::Attributed||r.from!=o.id{continue;}let target=scene.occurrences.get(&r.to)?;if target.scope!=o.scope||target.source_root!=o.source_root{return None;}
  for w in &r.source_attributes{if w["actualOriginalNativeMultiRoleSourceFrameCoverageEstablished"]!=true||w["actualSourceAttributedScopeConditionalOrModalUnresolved"]!=false{continue;}
   let role=w["actualNativeSourceEventArgumentRole"].as_str()?.to_owned();let rw=&w["actualSourceAttributedRoleWitness"];let text=rw["actualOriginalRolePhrase"].as_str()?;let negative=w["actualOriginalRoleLocalNegativePolarity"].as_bool()?;
   if rw["actualNativeSourceEventArgumentRole"].as_str()!=Some(role.as_str())||rw["actualOriginalRoleLocalNegativePolarity"].as_bool()!=Some(negative){return None;}
   let src=span_ref(o,w,&w["actualSourceByteSpanWitness"])?;if src!=statement||!r.source_facts.contains(&statement){return None;}
   let matches=target.source_attributes.iter().filter_map(|a|{let v=span_ref(target,a,&a["actualSourceByteSpanWitness"])?;if !target.source_facts.contains(&v)||!matches_relative(&statement,&v,&rw["actualOriginalRolePhraseSpan"]){return None;}
      let SourceRef::SelectedArtifactSpan{source_byte_span_digest,..}=&v else{return None};(asterion_store::persistence::hash(text.as_bytes())==*source_byte_span_digest).then_some(v)}).collect::<BTreeSet<_>>();if matches.len()!=1{return None;}
   let key=(r.id.clone(),role.clone(),negative,matches.into_iter().next()?);if !seen.insert(key){continue;}
   let role_refs=proof(r.source_facts.iter().chain(&target.source_facts).cloned().collect());refs.extend(role_refs.clone());roles.push(Role{role,original:norm(text),negative,occurrence:target.id.clone(),relation:r.id.clone(),refs:role_refs,witness:rw.clone()});
  }
 }
 let mut actual=roles.iter().map(|r|(r.role.clone(),r.original.clone(),r.negative)).collect::<Vec<_>>();let mut expected=expected;actual.sort();expected.sort();if actual!=expected{return None;}
 roles.sort_by_key(|r|(r.role.clone(),r.original.clone(),r.occurrence.clone(),r.negative));
 Some(Frame{event:format!("source-semantic-event:{}",fingerprint(&(&statement,&original,&o.id))),scope:o.scope.clone(),root:o.source_root.clone(),predicate,negative:e.negative,original,roles,refs:proof(refs),statement})
}
fn premises(f:&Frame,scope:&Scope,bindings:&[(String,Option<String>,Vec<SourceRef>)])->Vec<Premise>{
 let mapped=scope!=&f.scope;let event=if !mapped{f.event.clone()}else{format!("source-semantic-event:{}",fingerprint(&(&f.event,scope,bindings)))};
 let refs=proof(f.refs.iter().cloned().chain(bindings.iter().flat_map(|x|x.2.iter().cloned())).collect());
 let roles=f.roles.iter().zip(bindings).map(|(r,b)|json!({"actualNativeSourceEventArgumentRole":r.role,"actualOriginalAttributedName":r.original,"actualOriginalArgumentPolarity":r.negative,"actualConditionalBoundSourceOccurrence":b.0,"actualOriginalSourceRoleMentionOccurrence":r.occurrence,"actualOriginalSourceRoleOccurrenceRelation":r.relation,"actualOriginalSourceRoleWitness":r.witness,"actualOriginalSourceFactReferences":proof(r.refs.iter().chain(&b.2).cloned().collect()),"actualRequiredConditionalCrossMediaRoleMappingRelation":b.1,"conditionalBindingQualified":true})).collect::<Vec<_>>();
 let witness=json!({"schema":"asterion.control.native-original-selected-prose-event-premise/1","actualConditionalSourceSemanticEventId":event,"actualOriginalNativeSourceEventId":f.original,"actualOriginalSourceAttributedEventOccurrence":f.event,"actualOriginalSelectedSourceStatement":f.statement,"actualOriginalAttributedEventPredicate":f.predicate,"actualOriginalAttributedEventPolarity":f.negative,"actualOriginalSourceEventScope":f.scope,"actualTargetSourceScope":scope,"actualOriginalNativeEventArguments":roles,"actualOriginalSourceFactReferences":refs,"conditionalOriginalSourceEventFrameAnchorQualified":true,"actualCrossMediaSourceStatementContext":mapped,"actualIndependentTargetEventConfirmationEstablished":false,"sourceAttributedStatementNotPhysicalActionOrCausalFact":true});
 let subjects=bindings.iter().map(|x|x.0.clone()).collect::<Vec<_>>();let mut out=vec![Premise{atom:atom("event_relation",vec![json!(event),json!(f.predicate)],f.negative),subjects:subjects.clone(),refs:refs.clone(),witness:witness.clone()}];
 for (r,b) in f.roles.iter().zip(bindings){out.push(Premise{atom:atom("event_argument",vec![json!(event),json!(r.role),json!(b.0)],r.negative),subjects:subjects.clone(),refs:refs.clone(),witness:witness.clone()});}out
}
pub(super) fn extend(scene:&Scene,joint:&Value,grounding:&mut Grounding,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let mut adjacency=BTreeMap::<String,Vec<&Relation>>::new();for r in scene.relations.values().filter(|r|r.source_relation=="source-attributed-native-prose-event_role"){adjacency.entry(r.from.clone()).or_default().push(r);}
 if adjacency.is_empty(){return Ok(Value::Null);}
 let maps=super::super::source_cross_media_relational_proof::qualified_event_role_mappings(scene);let worlds=scene_worlds(joint);let mut work=grant["work"].as_u64().unwrap_or(10000)/6;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;let mut used=0u64;let mut deferred=0usize;let mut source_frames=0usize;let mut cross_frames=0usize;
 let mut add=|world:&str,scope:&Scope,ps:Vec<Premise>,grounding:&mut Grounding|{let size=ps.iter().map(|p|crate::cognition::engineering::resident_bytes(&p.witness).unwrap_or(u64::MAX)).fold(0u64,u64::saturating_add);if used.saturating_add(size)>memory{return false;}used+=size;grounding.local.entry((world.to_owned(),scope.clone())).or_default().extend(ps);true};
 for (id,rel) in adjacency{stop(c)?;let cost=1u64.saturating_add(rel.len() as u64);if work<cost{deferred+=1;continue;}work-=cost;let Some(o)=scene.occurrences.get(&id)else{continue};let Some(f)=frame(scene,o,&rel)else{continue};
  let local=f.roles.iter().map(|r|(r.occurrence.clone(),None,r.refs.clone())).collect::<Vec<_>>();
  for w in &worlds{stop(c)?;let Some(world)=w["conditionalSceneInterpretationId"].as_str()else{continue};if add(world,&f.scope,premises(&f,&f.scope,&local),grounding){source_frames+=1;}else{deferred+=1;}
   let selected=w["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten().filter(|r|r["conditionalSharedSourceRecurrenceSelected"]==true).filter_map(|r|r["actualSourceRelationId"].as_str()).collect::<BTreeSet<_>>();
   if selected.is_empty(){continue;}
   let mut scoped=BTreeMap::<(String,Scope),Vec<Vec<(String,Option<String>,Vec<SourceRef>)>>>::new();let mut complete=true;
   for (slot,r) in f.roles.iter().enumerate(){for (target,relation,refs) in maps.get(&r.occurrence).into_iter().flatten(){if work==0{complete=false;break;}work-=1;if !selected.contains(relation.as_str()){continue;}let Some(t)=scene.occurrences.get(target)else{continue};if t.scope==f.scope||t.source_root==f.root{continue;}
    let rows=scoped.entry((t.source_root.clone(),t.scope.clone())).or_insert_with(||vec![vec![];f.roles.len()]);rows[slot].push((target.clone(),Some(relation.clone()),proof(refs.iter().chain(&t.source_facts).cloned().collect())));
   }if !complete{break;}}
   if !complete{deferred+=1;continue;}
   for ((_root,scope),mut rows) in scoped{let mut b=Vec::new();for row in &mut rows{row.sort();row.dedup();if row.len()!=1{break;}b.push(row[0].clone());}if b.len()!=f.roles.len()||b.iter().map(|x|&x.0).collect::<BTreeSet<_>>().len()!=b.len(){continue;}
    if add(world,&scope,premises(&f,&scope,&b),grounding){cross_frames+=1;}else{deferred+=1;}
   }
  }
 }
 Ok(json!({"schema":"asterion.control.native-selected-source-prose-event-grounding/1","actualCompleteOriginalAttributedEventFramesAdmittedAcrossWorlds":source_frames,"actualCompleteSourceConditionalCrossMediaEventFramesAdmittedAcrossWorlds":cross_frames,"actualDeferredSourceFrameAdmissionCount":deferred,"actualOriginalSourceFrameNotIndependentlyObservedTargetEvent":true}))
}
