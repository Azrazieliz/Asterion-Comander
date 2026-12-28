//! Recurrent multi-event discourse graph. Exact source clause roots and
//! connector scopes generate an arbitrary bounded event graph, preserving
//! joint antecedents as hyperedges instead of inventing pairwise causes.
use super::*;
#[derive(Clone)]
struct ClauseEdge{parent:u64,child:u64,connector:u64,relation:Option<Relation>,coordinated:bool}
fn discover(nodes:&[Value],root:u64)->Option<(Vec<u64>,Vec<ClauseEdge>)>{
 let mut agenda=vec![root];let mut edges=vec![];let mut pos=0;
 while pos<agenda.len(){let head=agenda[pos];pos+=1;
  for n in children(nodes,head).filter(|n|matches!(rel(n),"advcl"|"conj")&&super::pos(n)=="VERB"){
   let child=id(n)?;if agenda.contains(&child){return None;}
   let (connector,relation,coordinated)=if rel(n)=="advcl"{let markers=children(nodes,child).filter_map(|m|connective(m).map(|r|(m,r))).collect::<Vec<_>>();let [(m,r)]=markers.as_slice()else{return None;};(id(m)?,Some(*r),false)}
   else{let markers=children(nodes,child).filter(|m|rel(m)=="cc"&&word(m).eq_ignore_ascii_case("and")).collect::<Vec<_>>();let [m]=markers.as_slice()else{return None;};(id(m)?,None,true)};
   if children(nodes,connector).next().is_some(){return None;}
   agenda.push(child);edges.push(ClauseEdge{parent:head,child,connector,relation,coordinated});if agenda.len()>10{return None;}
  }
 }
 if agenda.len()<3||!edges.iter().any(|e|e.relation.is_some()){return None;}Some((agenda,edges))
}
fn group(root:u64,edges:&[ClauseEdge])->Vec<u64>{let mut out=vec![root];let mut i=0;while i<out.len(){let v=out[i];i+=1;for e in edges.iter().filter(|e|e.coordinated&&e.parent==v){if !out.contains(&e.child){out.push(e.child);}}}out.sort_unstable();out}
fn group_parent(root:u64,edges:&[ClauseEdge])->bool{edges.iter().any(|e|e.coordinated&&e.child==root)}
fn collect_clause(nodes:&[Value],root:u64,roots:&BTreeSet<u64>,markers:&BTreeSet<u64>)->BTreeSet<u64>{
 let mut out=BTreeSet::from([root]);for _ in 0..64{let old=out.clone();out.extend(nodes.iter().filter(|n|n["head"].as_u64().is_some_and(|h|old.contains(&h))&&id(n).is_some_and(|i|!roots.contains(&i)&&!markers.contains(&i))).filter_map(id));if old==out{break;}}out
}
fn semantics(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(vec![]);};let Some(main)=nodes.iter().find(|n|n["head"]==0&&pos(n)=="VERB").and_then(id)else{return Ok(vec![]);};let Some((ordered,edges))=discover(nodes,main)else{return Ok(vec![]);};
 let roots=ordered.iter().copied().collect::<BTreeSet<_>>();let markers=edges.iter().map(|e|e.connector).collect::<BTreeSet<_>>();let mut covered=markers.clone();let mut options=vec![];let mut inherited=BTreeMap::<u64,BTreeSet<u64>>::new();
 for root in &ordered{
  let original=collect_clause(nodes,*root,&roots,&markers);if original.iter().any(|i|!covered.insert(*i)){return Ok(vec![]);}
  let mut selected=original.clone();let subject=children(nodes,*root).filter(|n|rel(n)=="nsubj").filter_map(id).collect::<Vec<_>>();
  let subject_evidence=match subject.as_slice(){[subject]=>{let ids=collect_clause(nodes,*subject,&roots,&markers);inherited.insert(*root,ids);Value::Null},[]=>{
   let Some(e)=edges.iter().find(|e|e.coordinated&&e.child==*root)else{return Ok(vec![]);};let Some(ids)=inherited.get(&e.parent).cloned()else{return Ok(vec![]);};selected.extend(ids.iter().copied());inherited.insert(*root,ids.clone());json!({"sourceConjunctionToken":e.connector,"originalSubjectTokenIds":ids,"inheritedFromClauseRoot":e.parent})
  },_=>return Ok(vec![])};
  let mut local=projected(g,*root,&selected,&markers);
  if subject_evidence.is_object(){if let Some(token)=local["tokens"].as_array_mut().and_then(|v|v.iter_mut().find(|n|subject_evidence["originalSubjectTokenIds"].as_array().into_iter().flatten().any(|i|i==&n["id"])&&rel(n)=="nsubj")){token["head"]=json!(root);}}
  let mut choices=vec![];for r in open_dialogue::event_description_candidates(s,model,&local,rank,memory/2,cancel)?{let mut d=descriptor(&r,&local,&s.text);d["sourceClauseRoot"]=json!(root);d["originalOwnClauseTokens"]=json!(original);d["inheritedSubjectEvidence"]=subject_evidence.clone();choices.push(d);}
  let mut seen=BTreeSet::new();choices.retain(|d|seen.insert(d["signature"].to_string()));if choices.is_empty(){return Ok(vec![]);}options.push((*root,choices));
 }
 if nodes.iter().any(|n|id(n).is_none_or(|i|!covered.contains(&i))){return Ok(vec![]);}
 let mut plans=vec![Vec::<Value>::new()];for (_,choices) in &options{let mut next=vec![];for prior in &plans{for c in choices{let mut v=prior.clone();v.push(c.clone());next.push(v);if next.len()>16{return Ok(vec![]);}}}plans=next;}
 let mut relations=vec![];
 for edge in &edges{if edge.coordinated{continue;}let Some(relation)=edge.relation else{continue;};
  let left=if relation.reverse(){group(edge.child,&edges)}else{group(edge.parent,&edges)};let right=if relation.reverse(){group(edge.parent,&edges)}else{group(edge.child,&edges)};
  // A connector attached to one conjunct need not scope over its coordinate
  // parent group. Preserve only the explicitly attached source constituency.
  let mut left=left;let mut right=right;if group_parent(edge.parent,&edges){if relation.reverse(){right=vec![edge.parent];}else{left=vec![edge.parent];}}
  let marker=nodes.iter().find(|n|id(n)==Some(edge.connector)).unwrap();
  relations.push(json!({"relation":relation.predicate(),"leftClauseRoots":left,"rightClauseRoots":right,"sourceMarker":{"text":word(marker),"span":marker["byteSpan"],"id":edge.connector},"jointScope":left.len()>1||right.len()>1,"groupRelationNotPairwise":left.len()>1||right.len()>1,"causalIdentificationEstablished":false}));
 }
 let contract=control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null);
 Ok(plans.into_iter().map(|events|json!({"eventNodes":events,"relations":relations,"sourceGraph":g,"originalSourceObligationContract":contract,"allOriginalSourceTokensCovered":true,"originalSourceRelationsNotExpandedByAssumption":true})).collect())
}
pub(super) fn candidates(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{semantics(s,model,g,rank,memory,cancel)}
pub(super) fn key(row:&Value)->String{json!([row["eventNodes"].as_array().into_iter().flatten().map(|n|json!([n["sourceClauseRoot"],n["signature"]])).collect::<Vec<_>>(),row["relations"].as_array().into_iter().flatten().map(|r|json!([r["relation"],r["leftClauseRoots"],r["rightClauseRoots"]])).collect::<Vec<_>>()]).to_string()}
fn relationship_atom(relation:&Value,event_ids:&BTreeMap<u64,String>)->Option<Atom>{
 let ids=|key:&str|relation[key].as_array()?.iter().map(|r|event_ids.get(&r.as_u64()?).cloned()).collect::<Option<Vec<_>>>();
 let mut left=ids("leftClauseRoots")?;let mut right=ids("rightClauseRoots")?;left.sort();right.sort();let predicate=relation["relation"].as_str()?;
 if left.len()==1&&right.len()==1{Some(edge_atom(predicate,&left[0],&right[0]))}
 else{Some(Atom{predicate:"event_reported_group_relation".into(),arguments:vec![json!(predicate),json!(left),json!(right)],negative:false})}
}
pub(super) fn setup(s:&mut Interaction,row:Value,ask:bool,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let mut mapping=BTreeMap::new();let ev=events(s);let mut facts=vec![];let mut unresolved=vec![];
 for d in row["eventNodes"].as_array().into_iter().flatten(){let Some(root)=d["sourceClauseRoot"].as_u64()else{return Ok(false);};
  if ask{let ids=match_events(&ev,d);if let [id]=ids.as_slice(){mapping.insert(root,id.clone());}else{unresolved.push(json!({"sourceClauseRoot":root,"candidateOccurrences":ids.iter().filter_map(|id|ev.get(id)).map(describe).collect::<Vec<_>>(),"sourceDescription":d}));}}
  else{let Some(id)=event_id(d)else{return Ok(false);};mapping.insert(root,id);facts.extend(event_atoms(d)?);}
 }
 if !unresolved.is_empty(){if ask&&!s.evidence.is_empty(){if let Some((proof,text))=super::super::super::source_event_proof::answer_graph(s,&row,None,grant,cancel)?{s.meaning=json!({"act":"source-event-relation-query","composition":SCHEMA,"originalSource":s.source,"sourceEventGraph":row,"externalEffectsAuthorized":false});s.answers=json!({"status":"source-qualified-native-event-graph","actualOriginalSourceEventGraphProof":proof,"eventIdentityNotAssumed":true,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text,"basis":"exact-original-source-joint-event-proof"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;return Ok(true);}return Ok(false);}s.meaning=json!({"act":"source-event-relation-query","composition":SCHEMA,"originalSource":s.source,"sourceEventGraph":row});s.answers=json!({"status":"source-event-graph-reference-unresolved","unresolvedEventDescriptions":unresolved,"eventIdentityNotAssumed":true});s.responses.push(json!({"text":"I understand the connected event descriptions, but at least one occurrence is missing or ambiguous. Which occurrence do you mean?"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;return Ok(true);}
 let relations=row["relations"].as_array().into_iter().flatten().filter_map(|r|relationship_atom(r,&mapping)).collect::<Vec<_>>();if relations.len()!=row["relations"].as_array().map(Vec::len).unwrap_or(0){return Ok(false);}
 let ids=mapping.values().cloned().collect::<Vec<_>>();let participants=row["eventNodes"].as_array().into_iter().flatten().flat_map(|d|d["sourceRoleWitness"]["meaning"]["sourceRoleParticipants"].as_array().into_iter().flatten().cloned()).collect::<Vec<_>>();
 if !ask{facts.extend(relations.clone());let mut seen=BTreeSet::new();facts.retain(|a|seen.insert(a.key()));}
 s.meaning=json!({"act":if ask{"source-event-relation-query"}else{"assert"},"composition":SCHEMA,"atoms":if ask{relations.clone()}else{facts},"eventGraphQuery":ask,"sourceEventGraph":row,"sourceEventReading":{"relation":"multi-event-source-graph","originalSourceObligationContract":row["originalSourceObligationContract"]},"targetEvents":ids,"sourceRoleParticipants":participants,"sourceEventRelationAtoms":relations,"originalSource":s.source,"sourceObligationContract":row["originalSourceObligationContract"],"causalIdentificationEstablished":false});
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"allOriginalConnectorScopesPreserved":true}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language="en".into();Ok(true)
}
pub(super) fn finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let ev=events(s);let mut reports=vec![];let mut surface=vec![];
 for a in atoms(&s.meaning)?{
  let (status,proof)=if a.predicate=="event_reported_group_relation"{let mut yes=vec![];let mut no=vec![];for f in s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)){if f.atom==a{yes.push(json!(f));}else if f.atom==a.opposite(){no.push(json!(f));}}
   let status=match(!yes.is_empty(),!no.is_empty()){(true,true)=>"inconsistent",(true,false)=>"supported",(false,true)=>"refuted",_=>"unknown"};(status,json!({"actualGroupSourceWitnesses":yes,"actualContraryWitnesses":no,"groupNotFlattenedIntoPairwiseRelations":true}))
  }else if let [a1,a2]=a.arguments.as_slice(){let(Some(left),Some(right))=(a1.as_str(),a2.as_str())else{continue;};let e=edges(s,&ev,&a.predicate,cancel);let strict=a.predicate=="event_before";let symmetric=matches!(a.predicate.as_str(),"event_overlap"|"event_temporal_association"|"event_reported_contrast");let yes=path(&e,left,right,strict,cancel).or_else(||symmetric.then(||path(&e,right,left,false,cancel)).flatten());let no=if strict{path(&e,right,left,true,cancel)}else{None};let neg=s.knowledge.bases.iter().any(|f|f.atom==a.opposite()&&!f.epistemic.conditional()&&f.valid.contains(s.time));let status=match(yes.is_some(),no.is_some()||neg){(true,true)=>"inconsistent",(true,false)=>"supported",(false,true)=>"refuted",_=>"unknown"};(status,json!({"actualSupportPath":path_receipt(&e,yes),"actualContraryPath":path_receipt(&e,no),"explicitContraryEvidence":neg,"onlyStrictPrecedenceTransitive":strict}))
  }else{continue;};
  reports.push(json!({"originalRelation":a,"status":status,"actualProof":proof,"causalIdentificationEstablished":false}));
  let mut names=vec![];let ids=if a.predicate=="event_reported_group_relation"{a.arguments.iter().skip(1).flat_map(|v|v.as_array().into_iter().flatten()).filter_map(Value::as_str).collect::<Vec<_>>()}else{a.arguments.iter().filter_map(Value::as_str).collect::<Vec<_>>()};
  for id in ids{if let Some(r)=surface_graph::realize_event(s,id,grant,cancel)?{if let Some(t)=r["text"].as_str(){names.push(t.to_owned());}}else if let Some(event)=ev.get(id){names.push(format!("{} {}",event.roles["subject"].as_str().unwrap_or(""),event.predicate));}}
  surface.push(format!("{} — {}: {}",names.join(" / "),a.predicate.replace("event_","").replace('_'," "),status));
 }
 let status=if reports.iter().any(|r|r["status"]=="inconsistent"){"inconsistent"}else if reports.iter().any(|r|r["status"]=="refuted"){"refuted"}else if !reports.is_empty()&&reports.iter().all(|r|r["status"]=="supported"){"supported"}else{"unknown"};
 s.answers=json!({"status":status,"sourceEventGraphReasoning":{"relationAssessments":reports,"originalCompleteEventGraph":s.meaning["sourceEventGraph"],"everyRelationSeparatelyVerified":true,"causalIdentificationEstablished":false,"unknownIsNotFalse":true},"closureComplete":s.knowledge.complete(),"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":format!("Here is what the retained event evidence establishes for each original relationship:\n{}",surface.join("\n"))}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(())
}

/// Explain a reported event through its actual source explanation network.
/// Each edge remains attributed and joint causes remain a set. Traversing
/// several reported explanations does not assert transitive causation.
pub(super) fn causal_ancestry(s:&Interaction,ev:&BTreeMap<String,Event>,targets:&[String],grant:&Value,cancel:&AtomicBool)->Result<Option<(String,Value)>,String>{
 let mut agenda=VecDeque::from(targets.iter().map(|t|(t.clone(),vec![t.clone()])).collect::<Vec<_>>());let mut expanded=BTreeSet::new();let mut routes=vec![];let mut cycles=vec![];let mut text=vec![];let direct=edges(s,ev,"event_reported_cause",cancel);
 let groups=s.knowledge.bases.iter().filter(|f|!f.atom.negative&&f.atom.predicate=="event_reported_group_relation"&&!f.epistemic.conditional()&&f.valid.contains(s.time)&&f.atom.arguments.first().and_then(Value::as_str)==Some("event_reported_cause")&&!s.knowledge.bases.iter().any(|o|o.atom==f.atom.opposite()&&!o.epistemic.conditional()&&o.valid.contains(s.time))).collect::<Vec<_>>();
 while let Some((target,route))=agenda.pop_front(){if cancel.load(Ordering::Acquire)||routes.len()>=24{break;}if !expanded.insert(target.clone()){continue;}
  let mut incoming=direct.iter().filter(|e|e.b==target).map(|e|(vec![e.a.clone()],e.fact.clone())).collect::<Vec<_>>();
  for f in &groups{let [_,cause,effects]=f.atom.arguments.as_slice()else{continue;};let Some(causes)=cause.as_array().and_then(|v|v.iter().map(|v|v.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>())else{continue;};let Some(effects)=effects.as_array()else{continue;};
   if effects.len()==1&&effects[0]==target&&causes.iter().all(|id|ev.contains_key(id)){incoming.push((causes,json!({"fact":f.id,"atom":f.atom,"sources":f.sources,"jointCauseScopePreserved":true})));}
  }
  for(causes,witness)in incoming{if causes.is_empty(){continue;}let mut labels=vec![];for id in &causes{let label=surface_graph::realize_event(s,id,grant,cancel)?.and_then(|r|r["text"].as_str().map(str::to_owned)).unwrap_or_else(||ev.get(id).map(|e|format!("{} {}",e.roles.get("subject").and_then(Value::as_str).unwrap_or(""),e.predicate)).unwrap_or_else(||id.clone()));labels.push(label);
    if route.contains(id){cycles.push(json!({"event":id,"originalPath":route,"sourceWitness":witness,"cyclicExplanationNotResolved":true}));}
    else if route.len()<8{let mut p=route.clone();p.push(id.clone());agenda.push_back((id.clone(),p));}
   }
   let target_label=surface_graph::realize_event(s,&target,grant,cancel)?.and_then(|r|r["text"].as_str().map(str::to_owned)).unwrap_or_else(||ev.get(&target).map(|e|format!("{} {}",e.roles.get("subject").and_then(Value::as_str).unwrap_or(""),e.predicate)).unwrap_or(target.clone()));
   text.push(format!("The source connects {} as {} explanation for {}",labels.join(" + "),if causes.len()>1{"a joint"}else{"an"},target_label));
   routes.push(json!({"effectEvent":target,"reportedCauseEvents":causes,"actualSourceWitness":witness,"downstreamExplanationPath":route,"jointCauseNotSplitIntoSeparateSufficientCauses":causes.len()>1,"causalIdentificationEstablished":false}));
  }
 }
 if routes.is_empty(){return Ok(None);}
 let mut prose=text.join("\n");if !cycles.is_empty(){prose.push_str("\nThe source has a circular explanation; I cannot resolve that into an independent causal account.");}
 prose.push_str("\nThese are connected reported explanations, not independently identified causal effects.");
 Ok(Some((prose,json!({"actualReportedExplanationHyperedges":routes,"cycles":cycles,"causalTransitivityNotAsserted":true,"jointCauseScopePreserved":true,"boundedTraversal":true,"externalEffectsAuthorized":false}))))
}
