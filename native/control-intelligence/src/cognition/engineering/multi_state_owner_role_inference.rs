//! Derive state identity across different source-language formals, temporal
//! outputs and original semantic roles. State ownership is inferred jointly
//! from actual typed source ports and exact original positive role mentions.
//! A writer need not read its own former value, and an observer need not
//! synthesize a replacement. No same-type-only state identity is permitted.
use super::*;

type R<T>=Result<T,String>;
#[derive(Clone,Copy,PartialEq,Eq)]enum Time{Unmarked,Before,After,Ambiguous}
fn parts(s:&str)->Vec<String>{let mut out=String::new();let mut lower=false;for c in s.chars(){if lower&&c.is_uppercase(){out.push(' ');}if c.is_alphanumeric(){out.extend(c.to_lowercase());}else{out.push(' ');}lower=c.is_lowercase()||c.is_numeric();}out.split_whitespace().map(str::to_owned).collect()}
fn marker(w:&str)->Time{match w{"old"|"prior"|"previous"|"before"|"current"|"initial"=>Time::Before,"new"|"next"|"after"|"updated"|"successor"=>Time::After,_=>Time::Unmarked}}
fn temporal(mut names:Vec<String>)->(Vec<String>,Time){let mut when=Time::Unmarked;
 // A temporal qualifier is structural only on a nonempty role name; an
 // entity named "current" in its own right remains an ordinary entity.
 while names.len()>1{
  let front=marker(&names[0]);let back=marker(names.last().unwrap());let (found,first)=if front!=Time::Unmarked{(front,true)}else if back!=Time::Unmarked{(back,false)}else{break;};
  when=if when==Time::Unmarked||when==found{found}else{Time::Ambiguous};if first{names.remove(0);}else{names.pop();}
 }(names,when)}
#[derive(Clone)]struct Role{id:String,name:String,aliases:BTreeSet<Vec<String>>,owners:BTreeSet<u64>,proof:Value}
fn roles(graph:&Value,objective:&str)->R<Vec<Role>>{
 let body=&graph["body"];if body["originalObjectiveSha256"]!=hash(objective)||graph["digest"]!=hash(&body.to_string()){return Err("E_INTEGRITY: original state identity requirement graph changed".into());}
 let positives=body["originalRequirementNodes"].as_array().into_iter().flatten().filter(|r|r["negativeDirectiveSignal"]!=true).filter_map(|r|Some((r["sourceClauseId"].as_u64()?,r["directEntityRoleCandidates"].as_array()?))).collect::<BTreeMap<_,_>>();
 let mut out=vec![];
 for row in body["entityRoleHypotheses"].as_array().into_iter().flatten(){
  let Some(id)=row["roleId"].as_str()else{continue;};if row["identityAlternatives"].as_array().is_some_and(|a|!a.is_empty()){continue;}
  let mut aliases=BTreeSet::new();let mut owners=BTreeSet::new();let mut proof=vec![];let mut preferred=None;
  for mention in row["originalMentions"].as_array().into_iter().flatten(){
   let Some(owner)=mention["linkedOriginalClause"].as_u64()else{continue;};if mention["exactSourcePronoun"]==true||mention["dualNominalActionCandidate"]==true||positives.get(&owner).is_none_or(|v|!v.iter().any(|r|r==id)){continue;}
   let mut names=vec![];let mut valid=true;
   for token in mention["sourceTokens"].as_array().into_iter().flatten(){
    let Some((a,z))=token["sourceSpan"][0].as_u64().zip(token["sourceSpan"][1].as_u64())else{valid=false;break;};
    let Some(text)=objective.get(a as usize..z as usize)else{valid=false;break;};if token["originalText"]!=text{valid=false;break;}names.extend(parts(text));
   }
   if !valid||names.is_empty(){continue;}let(base,when)=temporal(names);if base.is_empty()||when==Time::Ambiguous{continue;}
   if preferred.is_none()||when==Time::Unmarked{preferred=Some(base.clone());}aliases.insert(base);owners.insert(owner);proof.push(mention.clone());
  }
  if owners.len()<2||aliases.is_empty(){continue;}
  // Exact acquired head forms support the same source identity, but not
  // a generic synonym expansion or ungrounded semantic similarity.
  let compound=row["compoundSourceRole"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(parts).collect::<Vec<_>>();
  for head in row["sourceHeadForms"].as_array().into_iter().flatten().filter_map(Value::as_str){let mut full=compound.clone();full.extend(parts(head));let(base,when)=temporal(full);if !base.is_empty()&&when!=Time::Ambiguous{aliases.insert(base);}}
  let name=preferred.unwrap_or_else(||aliases.first().unwrap().clone()).join("_");
  if name.is_empty(){continue;}out.push(Role{id:id.into(),name,aliases,owners,proof:json!({"actualOriginalEntityRole":row,"actualAdmittedPositiveExactOwnerMentions":proof})});
 }
 // Distinct candidate entity identities must not collapse to a common
 // storage key just because their display/source spelling is alike.
 let mut count=BTreeMap::<String,usize>::new();for r in &out{*count.entry(r.name.clone()).or_default()+=1;}out.retain(|r|count[&r.name]==1);Ok(out)
}
fn owned(node:&Node,role:&Role)->bool{node.scope.iter().any(|x|role.owners.contains(x))||role.owners.contains(&node.id)}
fn hits<'a>(node:&Node,roles:&'a[Role],name:&[String])->Vec<&'a Role>{roles.iter().filter(|r|owned(node,r)&&r.aliases.contains(name)).collect()}
fn output_parts(name:&str,path:&str)->(Vec<String>,Time){let p=parts(name);let(base,when)=temporal(p.clone());if when!=Time::Unmarked{return(base,when);}
 // A source result can express its temporal role structurally, e.g.
 // /next/<role>. Use only a single exact adjacent temporal qualifier.
 let mut fields=path.rsplit('/');let _=fields.next();if let Some(parent)=fields.next(){let parent=parts(parent);if parent.len()==1{let m=marker(&parent[0]);if m!=Time::Unmarked{return(p,m);}}}(base,when)}
#[derive(Clone)]struct Read{formal:String,role:String,shape:Value}
#[derive(Clone)]struct Write{role:String,path:String,shape:Value}
#[derive(Clone)]struct Draft{node:usize,index:usize,reads:Vec<Read>,writes:Vec<Write>,score:usize}
fn drafts(nodes:&[Node],roles:&[Role],b:&mut Budget,c:&AtomicBool)->R<(Vec<Vec<Draft>>,Vec<Value>)>{
 let mut out=vec![];let mut unresolved=vec![];let mut retained=0u64;
 for(i,n)in nodes.iter().enumerate(){let mut local=vec![];
  for(index,m)in n.options.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native original state role binding".into());}b.spend(1,1)?;
   let Some(forms)=root_input(&m.input)else{continue;};if forms.keys().any(|name|source_projection::record_field_optional(&m.input,name)){continue;}
   // An acquired within-objective exact producer pin is not evidence that
   // a previous committed state may stand in for that particular invocation.
   if m.source["actualPinnedJointRoleInputOrigins"].as_object().is_some_and(|r|!r.is_empty()){unresolved.push(json!({"actualOriginalRequirement":n.id,"sourceMechanism":m.identity,"actualOriginalExactWithinObjectiveProducerDependenciesPreserved":m.source["actualPinnedJointRoleInputOrigins"],"actualOriginalTemporalStateInterpretationWouldNeedSeparateProof":true}));continue;}
   let mut reads=vec![];let mut writes=vec![];let mut failed=false;
   for(name,shape)in forms{b.spend(1,1)?;let(base,when)=temporal(parts(name));let linked=hits(n,roles,&base);if linked.is_empty(){continue;}
    if linked.len()!=1||matches!(when,Time::After|Time::Ambiguous)||!shape_valid(shape){failed=true;break;}
    let role=linked[0];if ["actualPinnedObjectiveSourceRolePublicInputs","actualPinnedOriginalPublicInputRoles"].iter().any(|key|m.source[*key].get(name).is_some())||reads.iter().any(|r:&Read|r.role==role.name){failed=true;break;}reads.push(Read{formal:name.clone(),role:role.name.clone(),shape:shape.clone()});
   }
   if failed{unresolved.push(json!({"actualOriginalRequirement":n.id,"sourceMechanism":m.identity,"actualAmbiguousOrContradictoryStateInputRoles":true}));continue;}
   let mut projections=vec![];fields(&m.output,"",&mut projections)?;
   for(name,path,shape)in projections{b.spend(1,1)?;let(base,when)=output_parts(&name,&path);if when!=Time::After{continue;}let linked=hits(n,roles,&base);if linked.is_empty(){continue;}
    if linked.len()!=1||!shape_valid(&shape){failed=true;break;}let role=linked[0];
    if writes.iter().any(|r:&Write|r.role==role.name||r.path==path){failed=true;break;}writes.push(Write{role:role.name.clone(),path,shape});
   }
   if failed{unresolved.push(json!({"actualOriginalRequirement":n.id,"sourceMechanism":m.identity,"actualAmbiguousOriginalStateSuccessorRoles":true}));continue;}
   if reads.is_empty()&&writes.is_empty(){continue;}
   // Input and output bindings may be grounded independently. A producer
   // of a new value can legitimately have no read of that same state slot.
   retained=retained.saturating_add(reads.iter().map(|r|r.shape.to_string().len() as u64+r.formal.len() as u64+r.role.len() as u64).sum::<u64>()).saturating_add(writes.iter().map(|w|w.shape.to_string().len() as u64+w.path.len() as u64+w.role.len() as u64).sum::<u64>());
   if retained.saturating_mul(4)>b.memory_limit()/4{return Err("E_RESOURCE: native original state typed role inventory".into());}
   local.push(Draft{node:i,index,score:m.score,reads,writes});
  }
  out.push(local);
 }Ok((out,unresolved))
}
fn compatible(selected:&[&Draft])->bool{
 let mut types=BTreeMap::<&str,&Value>::new();for d in selected{for r in &d.reads{if types.get(r.role.as_str()).is_some_and(|t|!exact_equivalent(t,&r.shape)){return false;}types.entry(&r.role).or_insert(&r.shape);}}
 for d in selected{for w in &d.writes{if types.get(w.role.as_str()).is_some_and(|t|!implies(&w.shape,t).unwrap_or(false)){return false;}}}true
}
fn complete(nodes:&[Node],roles:&[Role],selected:&[&Draft],relations:&BTreeSet<(u64,u64)>)->Option<(Vec<Slot>,Vec<Operation>,Value)>{
 if selected.len()<2||!compatible(selected){return None;}let mut slots=BTreeMap::<String,Slot>::new();let mut reached=BTreeMap::<String,BTreeSet<usize>>::new();
 for d in selected{for r in &d.reads{let slot=slots.entry(r.role.clone()).or_insert_with(||Slot{name:r.role.clone(),shape:r.shape.clone(),mechs:BTreeSet::new(),writers:BTreeSet::new()});slot.mechs.insert(d.node);reached.entry(r.role.clone()).or_default().insert(d.node);}}
 for d in selected{for w in &d.writes{let slot=slots.get_mut(&w.role)?;slot.writers.insert(d.node);reached.entry(w.role.clone()).or_default().insert(d.node);}}
 if slots.len()<2||slots.values().any(|s|s.mechs.is_empty()||s.writers.is_empty()||!s.writers.iter().any(|a|s.mechs.iter().any(|z|a!=z&&relation_possible(nodes,*a,*z,relations)))){return None;}
 let mut ops=vec![];for d in selected{let n=&nodes[d.node];let m=n.options.get(d.index)?.clone();let reads=d.reads.iter().map(|r|(r.formal.clone(),r.role.clone())).collect::<BTreeMap<_,_>>();let writes=d.writes.iter().map(|w|(w.role.clone(),w.path.clone())).collect::<BTreeMap<_,_>>();let args=obj(root_input(&m.input)?.iter().filter(|(k,_)|!reads.contains_key(*k)).map(|(k,v)|(k.clone(),v.clone())));
  ops.push(Operation{node:d.node,mechanism:m,reads,writes,arguments:args,module:format!("native_state_action_{}",d.node),command:format!("source-action-{}",n.id)});
 }
 let mut dependencies=vec![];for a in &ops{for z in &ops{if a.node==z.node{continue;}let shared=a.writes.keys().filter(|name|z.reads.values().any(|role|role==*name)).collect::<Vec<_>>();
  if !shared.is_empty(){dependencies.push(json!({"actualOriginalProducerRequirement":nodes[a.node].id,"actualOriginalConsumerRequirement":nodes[z.node].id,"actualSharedStateRoles":shared,"actualOriginalSourceProducerPaths":a.writes,"actualOriginalSourceConsumerFormals":z.reads,"actualIndependentHistoryOutcomeRequired":true}));}
 }}
 // Independent slots need not be forced into one fictitious joint state
 // update; this specific source alternative requires a real cross-slot
 // dependency through an operation's state inputs/outputs.
 if dependencies.is_empty()||!ops.iter().any(|op|op.reads.values().any(|read|op.writes.keys().any(|write|write!=read))||op.reads.values().collect::<BTreeSet<_>>().len()>1&&!op.writes.is_empty()){return None;}
 let proof=json!({"actualOriginalCanonicalStateOwnerRoles":roles.iter().filter(|r|slots.contains_key(&r.name)).map(|r|json!({"roleId":r.id,"slot":r.name,"actualOwnerRoleProof":r.proof,"actualExactSourceRoleNameAlternatives":r.aliases,"actualOriginalRoleOccurrences":r.owners})).collect::<Vec<_>>(),"actualOriginalBiDirectionalTypedStateIdentityCompatibilityRequired":true,"actualOriginalCommandStateDataflow":dependencies,"actualOriginalStateReaderAndWriterRoles":reached,"actualStateIdentityIsArchitectureHypothesis":true,"actualIndependentOwnerHistoryAssessmentRequired":true});
 Some((slots.into_values().collect(),ops,proof))
}
pub(super) fn discover(q:&Value,nodes:&[Node],objective:&str,relations:&BTreeSet<(u64,u64)>,b:&mut Budget,c:&AtomicBool)->R<(Vec<Slot>,Vec<Operation>,Value)>{
 let graph=&q["nativeOriginalRequirementGraph"];if !graph.is_object(){return Ok((vec![],vec![],Value::Null));}let roles=roles(graph,objective)?;if roles.len()<2{return Ok((vec![],vec![],json!({"actualOriginalSharedTemporalStateRolesUnresolved":true})));}let (options,unresolved)=drafts(nodes,&roles,b,c)?;
 let mut frontier=vec![Vec::<Option<usize>>::new()];let mut best=None::<((usize,usize,usize,usize),Vec<Slot>,Vec<Operation>,Value,String)>;let mut ties=BTreeMap::<String,Value>::new();let mut tie_bytes=0u64;let mut pending=false;let mut visited=0u64;
 while let Some(prefix)=frontier.pop(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native original joint state architecture search".into());}if b.spend(1,1).is_err(){pending=true;break;}
  let selected=prefix.iter().enumerate().filter_map(|(i,k)|k.and_then(|k|options[i].get(k))).collect::<Vec<_>>();
  if !compatible(&selected){continue;}
  // All remaining source components are allowed; the work grant, not
  // the number of fields or domain operations, bounds this search page.
  let mut possible=selected.iter().flat_map(|d|nodes[d.node].scope.iter().copied()).collect::<BTreeSet<_>>();
  for(i,rows)in options.iter().enumerate().skip(prefix.len()){if !rows.is_empty(){possible.extend(nodes[i].scope.iter().copied());}}
  if best.as_ref().is_some_and(|(score,_,_,_,_)|possible.len()<score.0){continue;}
  if prefix.len()==options.len(){visited=visited.saturating_add(1);let Some((slots,ops,proof))=complete(nodes,&roles,&selected,relations)else{continue;};
   let rank=(selected.iter().flat_map(|d|nodes[d.node].scope.iter().copied()).collect::<BTreeSet<_>>().len(),slots.len(),selected.iter().map(|d|d.reads.len()+d.writes.len()).sum::<usize>(),selected.iter().map(|d|d.score).sum::<usize>());
   let pin=digest("control.original-owner-role-state-construction",&json!(ops.iter().map(|o|json!({"node":o.node,"source":o.mechanism.identity,"root":o.mechanism.root,"reads":o.reads,"writes":o.writes})).collect::<Vec<_>>()))?;
   if best.as_ref().is_none_or(|(old,_,_,_,_)|rank>*old){ties.clear();tie_bytes=0;best=Some((rank,slots,ops,proof,pin));}else if let Some((old,_,_,_,first))=&best{if rank==*old&&&pin!=first&&!ties.contains_key(&pin){let alternative=json!({"actualOriginalStateArchitectureDigest":pin,"actualOperations":ops.iter().map(|o|json!({"actualOriginalRequirement":nodes[o.node].id,"source":o.mechanism.identity,"root":o.mechanism.root,"reads":o.reads,"writes":o.writes})).collect::<Vec<_>>(),"actualOriginalSlots":slots.iter().map(|s|json!({"name":s.name,"shape":s.shape})).collect::<Vec<_>>()});tie_bytes=tie_bytes.saturating_add(alternative.to_string().len() as u64);ties.insert(pin,alternative);if tie_bytes.saturating_mul(4)>b.memory_limit()/8{pending=true;break;}}}continue;
  }
  let at=prefix.len();let bytes=(frontier.len() as u64+options[at].len() as u64+1).saturating_mul((at as u64+1).saturating_mul(32));
  if bytes>b.memory_limit()/8{pending=true;break;}let mut skip=prefix.clone();skip.push(None);frontier.push(skip);
  let mut positions=(0..options[at].len()).collect::<Vec<_>>();positions.sort_by_key(|i|options[at][*i].score);for i in positions{let mut next=prefix.clone();next.push(Some(i));frontier.push(next);}
 }
 let mut report=json!({"actualOriginalOwnerRoleStateSearchVisited":visited,"actualOriginalStateRoleSearchComplete":!pending,"actualOriginalStateRoleSearchNeedsRenewal":pending,"actualOriginalUnresolvedOperationRoleAlternatives":unresolved,"actualCompetingEquallyRankedSourceArchitectureDigests":ties.keys().collect::<Vec<_>>(),"actualCompetingEquallyRankedSourceArchitectureAlternatives":ties,"actualIndependentOwnerStateMeaningEstablished":false});
 let Some((rank,slots,ops,proof,pin))=best else{return Ok((vec![],vec![],report));};report["actualBestOriginalSourceArchitecture"]=proof;report["actualBestOriginalStateArchitectureDigest"]=json!(pin);report["actualBestOriginalStateArchitectureRank"]=json!(rank);
 if !ties.is_empty(){report["actualOriginalStateArchitectureChoiceUnresolved"]=json!(true);return Ok((vec![],vec![],report));}
 report["actualProvisionalSourceArchitectureRetainedWhileSearchPending"]=json!(pending);Ok((slots,ops,report))
}

/// Freeze independent evaluation obligations from exact source operations,
/// typed role projections and the original goal rather than candidate outputs.
/// No expected behavior values, initial state or host execution are invented.
pub(super) fn assessment(objective:&str,architecture:&Value,ops:&[Operation],nodes:&[Node],program:&Value)->R<Value>{
 let operations=ops.iter().map(|op|json!({"actualOriginalRequirement":nodes[op.node].id,"originalRequirementIds":nodes[op.node].scope,"actualOriginalRequirementSourceSpan":nodes[op.node].span,"actualOriginalSourceMechanismIdentity":op.mechanism.identity,"actualOriginalSourceBinding":op.mechanism.source,"actualOriginalSourceProgramDigest":digest("control.target-source-program",&op.mechanism.program).ok(),"actualOriginalCommand":op.command,"actualOriginalSourceArgumentShape":op.mechanism.input,"actualOriginalSourceResultShape":op.mechanism.output,"actualOriginalTypedPublicArguments":op.arguments,"actualOriginalSourceFormalStateReads":op.reads,"actualOriginalSourceResultStateWrites":op.writes,"actualAssessAgainstOriginalGoalAndSeparateReviewedSource":true})).collect::<Vec<_>>();
 let mut histories=vec![];for a in ops{for z in ops{if a.node==z.node{continue;}let roles=a.writes.keys().filter(|k|z.reads.values().any(|r|r==*k)).collect::<Vec<_>>();if roles.is_empty(){continue;}
  histories.push(json!({"actualOriginalStateProducerCommand":a.command,"actualOriginalStateConsumerCommand":z.command,"actualSourceSharedStateRoles":roles,"actualProducerOutputPaths":a.writes,"actualConsumerFormalStateInputs":z.reads,"actualIndependentOriginalHistoryRequired":"derive original admissible initial state and inputs independently; observe producer commit, reopen retained state, then observe consumer using exact producer result; verify unaffected state and original rejection/no-commit behavior separately","actualCandidateDoesNotSupplyExpectedStateOrAnswer":true}));
 }}
 let body=json!({"schema":"asterion.control.original-owner-role-state-assessment-plan/1","originalObjectiveSha256":hash(objective),"actualNativeStateProgramDigest":digest("control.target-source-program",program)?,"actualOriginalStateShape":architecture["stateShape"],"actualOriginalOperationAssessments":operations,"actualOriginalCrossOperationHistoryAssessments":histories,"actualOriginalIndependentInterfaceAssessments":["original typed arguments identify the same source role across navigation and state transition","review state identity, selection, operation result, ambiguous role and invalid input against original owner requirements","independently inspect cancellation, restart, revision conflict and rejected source operation with no unintended state change"],"actualIndependentOriginalInitialStateAndExpectedValuesRequired":true,"actualCandidateExpectedBehaviorLabelsUsed":false,"actualIndependentAssessmentExecuted":false,"actualOriginalHostBehaviorEstablished":false,"externalEffectsAuthorized":false});Ok(json!({"body":body,"digest":digest("control.original-owner-role-state-assessment",&body)?}))
}
