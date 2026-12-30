//! Source-only causal portfolio for a whole original engineering objective.
//! Individual construction mechanisms are fallible hypotheses. Determine
//! what each actually changes, which original callers could observe it, and
//! which independent original requirements motivate those changes. Compose
//! compatible transactions rather than treating the first specialist as the
//! entire objective. Source reachability is not execution or owner intent.
use super::*;

fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
struct Edit{path:String,start:usize,end:usize,before:String,after:String}
impl Edit{
 fn row(&self)->Value{json!({"path":self.path,"startByte":self.start,"endByte":self.end,"before":self.before,"after":self.after})}
 fn compatible(&self,other:&Self)->bool{self==other||self.path!=other.path||self.start!=other.start&&(self.end<=other.start||other.end<=self.start)}
 fn intersects(&self,a:usize,z:usize)->bool{if self.start==self.end{a<=self.start&&self.start<z}else{self.start<z&&a<self.end}}
}
#[derive(Clone)]struct Plan{members:BTreeSet<usize>,edits:BTreeSet<std::sync::Arc<Edit>>,direct:BTreeSet<String>,requirements:BTreeSet<u64>,proof:Vec<std::sync::Arc<Value>>}
struct SourceGraph<'a>{declarations:BTreeMap<String,Value>,callers:BTreeMap<String,Vec<(String,Value)>>,unresolved_callers:BTreeMap<String,Vec<Value>>,requirements:BTreeMap<u64,&'a Value>,anchors:BTreeMap<String,BTreeSet<u64>>,anchor_evidence:BTreeMap<(String,u64),Vec<Value>>,restriction_hypotheses:BTreeMap<String,BTreeSet<u64>>}
impl<'a> SourceGraph<'a>{
 fn new(index:&Value,roles:&Value,requirement_graph:&'a Value,documentary:&Value,targets:&[(source_port_inventory::Declaration,Value,Vec<Value>)],objective:&str,b:&mut Budget,c:&AtomicBool)->Result<Self,String>{
  let mut declarations=roles["actualAllOriginalSourceDeclarationsRetained"].as_object().into_iter().flatten().map(|(id,row)|(id.clone(),row.clone())).collect::<BTreeMap<_,_>>();
  // When the lexical/semantic search grant could not finish, the exact
  // already validated original source index is still usable for typed
  // contract binding and caller reasoning. Do not lose that information.
  if declarations.is_empty(){for unit in index["units"].as_array().into_iter().flatten(){let Some(path)=unit["path"].as_str()else{continue;};for row in unit["file"]["symbols"].as_array().into_iter().flatten(){b.spend(0,1)?;let Some(id)=row["id"].as_str()else{continue;};let value=json!({"actualOriginalSourceIdentity":id,"originalName":row["name"],"actualOriginalSourcePath":path,"actualOriginalSourceSha256":unit["sourceSha256"],"actualOriginalDeclarationSpan":[row["byte_start"],row["byte_end"]],"actualOriginalSourceKind":row["kind"],"actualOriginalSourceLanguage":unit["language"],"actualEligibleForOriginalGoalSourceRoleHypothesis":production(path),"actualRuntimeBehaviorEstablished":false});if declarations.insert(id.into(),value).is_some(){return Err("E_INTEGRITY: duplicate source causal declaration identity".into());}}}}
  let mut callers=BTreeMap::<String,Vec<(String,Value)>>::new();let mut unresolved_callers=BTreeMap::<String,Vec<Value>>::new();
  for link in super::super::super::repository_architecture_repair::structural_call_links(index,c)?{
   b.spend(0,1)?;let Some(caller)=link["caller"].as_str().filter(|id|declarations.contains_key(*id))else{continue;};let names=link["candidateSymbols"].as_array().into_iter().flatten().filter_map(|row|row["symbol"].as_str()).filter(|id|declarations.contains_key(*id)).collect::<BTreeSet<_>>();
   if names.len()==1&&link["resolution"]!="ambiguous"&&link["resolution"]!="unresolved"{
    let target=names.iter().next().unwrap().to_string();callers.entry(target).or_default().push((caller.to_owned(),link));
   }else{for target in names{unresolved_callers.entry(target.into()).or_default().push(link.clone());}}
  }
  let requirements=requirement_graph["body"]["originalRequirementNodes"].as_array().into_iter().flatten().filter_map(|row|Some((row["sourceClauseId"].as_u64()?,row))).collect::<BTreeMap<_,_>>();let mut anchors=BTreeMap::<String,BTreeSet<u64>>::new();let mut anchor_evidence=BTreeMap::<(String,u64),Vec<Value>>::new();let mut restriction_hypotheses=BTreeMap::<String,BTreeSet<u64>>::new();
  for row in roles["actualOriginalUnexecutedSourceRoleBindings"].as_array().into_iter().flatten(){let Some(id)=row["originalRequirement"]["sourceClauseId"].as_u64()else{continue;};let Some(&requirement)=requirements.get(&id)else{continue;};if row["originalRequirement"]!=*requirement{return Err("E_INTEGRITY: original causal source role requirement identity changed".into());}
   // A selected original source-role hypothesis is still not an
   // established semantic identity. Tied alternatives, conditional or
   // negative requirements cannot silently become positive edit purposes.
   if requirement["negativeDirectiveSignal"]==true{if let Some(role)=row["actualUniqueSourceRoleHypothesis"].as_str().filter(|n|declarations.contains_key(*n)){restriction_hypotheses.entry(role.into()).or_default().insert(id);}continue;}
   if requirement["negativeDirectiveSignal"]!=false||!requirement["actionHypotheses"].as_array().is_some_and(|v|v.iter().any(|a|a=="original-predicted-action")){continue;}
   if let Some(role)=row["actualUniqueSourceRoleHypothesis"].as_str().filter(|n|declarations.contains_key(*n)){anchors.entry(role.into()).or_default().insert(id);anchor_evidence.entry((role.into(),id)).or_default().push(json!({"actualOriginalStructuralSourceRoleHypothesis":row["actualContextualStructuralRoleDisambiguation"],"actualOriginalSelectedSourceRole":role,"actualOriginalTopRankedRoleAlternatives":row["actualOriginalCandidateRoleBindings"].as_array().into_iter().flatten().take_while(|r|row["actualOriginalCandidateRoleBindings"][0]["rank"]==r["rank"]).collect::<Vec<_>>(),"actualOriginalAllRoleCandidatesRetainedInStaticArchitecture":true}));}
  }
  // Exact typed objective clauses can disambiguate source-role ownership
  // even when a lexical predicate and source function name do not agree.
  // Source docstrings alone do not grant an unrelated requested change.
  let target_by_name=targets.iter().map(|(d,_,_)|(d.name.as_str(),&d.entry)).collect::<BTreeMap<_,_>>();let mut typed=BTreeMap::<u64,BTreeMap<String,Vec<Value>>>::new();
  for mapping in documentary["derivedRequirements"].as_array().into_iter().flatten(){b.spend(1,1)?;let w=&mapping["source"];if w["sourcePath"]!="original-owner-objective"||w["sourceSha256"]!=sha(objective){continue;}let Some((a,z))=w["sourceSpan"][0].as_u64().zip(w["sourceSpan"][1].as_u64())else{continue;};let (Ok(a),Ok(z))=(usize::try_from(a),usize::try_from(z))else{continue;};if a>=z||objective.get(a..z)!=w["originalRequirement"].as_str(){continue;}
   let Some(entry)=mapping["publicPort"].as_str().and_then(|n|target_by_name.get(n))else{continue;};let matches=declarations.iter().filter(|(_,r)|r["actualOriginalSourcePath"]==entry["path"]&&r["originalName"]==entry["symbol"]&&r["actualOriginalSourceKind"]=="function").map(|(id,_)|id).collect::<Vec<_>>();let [source_role]=matches.as_slice()else{continue;};
   for(&id,requirement)in &requirements{let Some((p,q))=requirement["predicateSpan"][0].as_u64().zip(requirement["predicateSpan"][1].as_u64())else{continue;};if requirement["negativeDirectiveSignal"]!=false||p<a as u64||q>z as u64||p>=q{continue;}if !requirement["actionHypotheses"].as_array().is_some_and(|v|v.iter().any(|a|a=="original-predicted-action"||a=="coordinated-original-action-alternative")){continue;}
    typed.entry(id).or_default().entry(source_role.as_str().to_owned()).or_default().push(json!({"actualExactOriginalTypedSourceContract":mapping,"actualOriginalSourceDeclarationIdentity":source_role,"actualOriginalRequirementPredicateSpan":requirement["predicateSpan"],"actualOriginalTypedContractSemanticsStillHypothetical":true}));
   }
  }
  for(id,candidates)in typed{let lexical=anchors.iter().filter(|(_,ids)|ids.contains(&id)).map(|(role,_)|role.clone()).collect::<BTreeSet<_>>();for ids in anchors.values_mut(){ids.remove(&id);}if candidates.len()==1{let(role,mut evidence)=candidates.into_iter().next().unwrap();anchors.entry(role.clone()).or_default().insert(id);evidence.push(json!({"actualOriginalLexicalCompetingRoleHypotheses":lexical,"actualTypedOwnerClausePreferredForSourceConstruction":true,"actualOriginalIntentIndependentlyEstablished":false}));anchor_evidence.entry((role,id)).or_default().extend(evidence);}else{let roles=candidates.keys().cloned().collect::<BTreeSet<_>>();for(role,mut evidence)in candidates{evidence.push(json!({"actualCompetingTypedOwnerSourceRoleHypotheses":roles,"actualOriginalLexicalCompetingRoleHypotheses":lexical,"actualOriginalSourceRoleChoiceUnresolved":true}));anchor_evidence.entry((role,id)).or_default().extend(evidence);}}}
  Ok(Self{declarations,callers,unresolved_callers,requirements,anchors,anchor_evidence,restriction_hypotheses})
 }
 fn direct(&self,e:&Edit)->BTreeSet<String>{
  let candidates=self.declarations.iter().filter_map(|(id,row)|{if row["actualOriginalSourcePath"]!=e.path||row["actualOriginalSourceKind"]!="function"||row["actualEligibleForOriginalGoalSourceRoleHypothesis"]!=true{return None;}let a=usize::try_from(row["actualOriginalDeclarationSpan"][0].as_u64()?).ok()?;let z=usize::try_from(row["actualOriginalDeclarationSpan"][1].as_u64()?).ok()?;(a<z&&e.intersects(a,z)).then_some((id,a,z))}).collect::<Vec<_>>();
  // Retain every smallest intersecting declaration. An outer class or
  // closure is not a second edit when its exact child owns the span.
  candidates.iter().filter(|(id,a,z)|!candidates.iter().any(|(other,l,r)|other!=id&&a<=l&&r<=z&&(a<l||r<z))).map(|(id,_,_)|id.as_str().to_owned()).collect()
 }
 fn effects(&self,edits:&BTreeSet<Edit>,b:&mut Budget,c:&AtomicBool)->Result<(BTreeSet<String>,BTreeSet<u64>,Vec<Value>),String>{
  let mut direct=BTreeSet::new();let mut per_edit=vec![];for e in edits{b.spend(1,self.declarations.len()as u64)?;let owners=self.direct(e);direct.extend(owners.iter().cloned());per_edit.push(json!({"actualOriginalSourceEdit":e.row(),"actualDirectlyChangedOriginalDeclarations":owners,"actualOriginalSupportingOrUnresolvedFileLevelEdit":owners.is_empty()}));}
  let mut requirements=BTreeSet::new();let mut proofs=vec![];let mut restricted=false;
  // A file-level import can support the atomic mechanism transaction, but
  // without a related declaration in that file it cannot establish a role.
  if edits.iter().any(|e|self.direct(e).is_empty()&&!direct.iter().any(|id|self.declarations[id]["actualOriginalSourcePath"]==e.path)){return Ok((direct,requirements,per_edit));}
  for affected in &direct{
   let mut pending=VecDeque::from([affected.clone()]);let mut seen=BTreeSet::from([affected.clone()]);let mut next=BTreeMap::<String,(String,Value)>::new();let mut ambiguity=Vec::new();
   while let Some(node)=pending.pop_front(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source change causal analysis".into());}b.spend(1,1)?;
    if let Some(ids)=self.anchors.get(&node){let mut chain=Vec::new();let mut at=node.clone();while at!=*affected{let Some((callee,edge))=next.get(&at)else{return Err("E_INTEGRITY: original source consequence chain identity".into());};chain.push(json!({"actualOriginalCaller":at,"actualOriginalCallee":callee,"actualOriginalCallEvidence":edge}));at=callee.clone();}
     for id in ids{requirements.insert(*id);proofs.push(json!({"actualOriginalRequirementId":id,"actualOriginalRequirement":self.requirements[id],"actualOriginalRequirementRoleHypothesis":node,"actualOriginalSourceRequirementBindingEvidence":self.anchor_evidence.get(&(node.clone(),*id)),"actualDirectlyChangedSourceRole":affected,"actualConditionalSourceDependencyChain":chain,"actualOriginalSourceEffectMode":if node==*affected{"direct-source-body-change"}else{"possible-upstream-caller-consequence"},"actualObservedEffectEstablished":false,"actualOriginalExecutionConditionsEstablished":false}));}
    }
    if let Some(ids)=self.restriction_hypotheses.get(&node){restricted=true;for id in ids{proofs.push(json!({"actualPotentiallyAffectedOriginalNegativeDirective":self.requirements[id],"actualOriginalRestrictionSourceRoleHypothesis":node,"actualOriginalChangedRole":affected,"actualOriginalConstraintPreservationUnresolved":true,"actualOriginalConstraintContradictionEstablished":false}));}}
    ambiguity.extend(self.unresolved_callers.get(&node).into_iter().flatten().cloned());
    for(caller,link)in self.callers.get(&node).into_iter().flatten(){b.spend(0,1)?;if seen.insert(caller.clone()){next.insert(caller.clone(),(node.clone(),link.clone()));pending.push_back(caller.clone());}}
   }
   proofs.push(json!({"actualDirectlyChangedSourceRole":affected,"actualOriginalPotentiallyAffectedSourceDeclarations":seen,"actualUnresolvedOriginalDispatchConsequences":ambiguity,"actualOriginalCallerReachabilityIsNotExecution":true}));
  }
  proofs.extend(per_edit);if restricted{requirements.clear();}b.memory(&json!(proofs))?;Ok((direct,requirements,proofs))
 }
}
fn span_row(path:&str,row:&Value)->Option<Edit>{let (a,z)=row["startByte"].as_u64().zip(row["endByte"].as_u64()).or_else(||row["actualOriginalStaticSourceBodySpan"][0].as_u64().zip(row["actualOriginalStaticSourceBodySpan"][1].as_u64()))?;Some(Edit{path:path.into(),start:usize::try_from(a).ok()?,end:usize::try_from(z).ok()?,before:row["before"].as_str().or_else(||row["actualOriginalSourceBodyBefore"].as_str())?.into(),after:row["after"].as_str().or_else(||row["actualOriginalSourceBodyReplacement"].as_str())?.into()})}
fn apply(old:&str,edits:&[&Edit])->Result<String,String>{let mut text=old.to_owned();let mut rows=edits.to_vec();rows.sort_by_key(|e|std::cmp::Reverse(e.start));let mut edge=old.len();let mut previous=None;
 for e in rows.iter(){if e.start>e.end||e.end>edge||previous==Some(e.start)||old.get(e.start..e.end)!=Some(e.before.as_str()){return Err("E_INTEGRITY: original causal transaction has overlapping or changed source preimage".into());}text.replace_range(e.start..e.end,&e.after);edge=e.start;previous=Some(e.start);}
 // Verify reversibility from the exact complete combined replacement.
 let mut reverse=text.clone();for e in rows.iter().rev(){let end=e.start+e.after.len();if reverse.get(e.start..end)!=Some(e.after.as_str()){return Err("E_INTEGRITY: original causal transaction reverse preimage".into());}reverse.replace_range(e.start..end,&e.before);}if reverse!=old{return Err("E_INTEGRITY: original causal transaction rollback".into());}Ok(text)
}
fn edits_for(original:&BTreeMap<String,&Value>,proposal:&Value,c:&AtomicBool)->Result<Option<BTreeSet<Edit>>,String>{
 let(revised,_,_)=repository::snapshot_index_identity(&proposal["candidateSnapshot"],c)?;if original.keys().ne(revised.keys()){return Ok(None);}let mut edits=BTreeSet::new();
 for(path,o)in original{let n=revised[path];let old=o["source"].as_str().ok_or("E_SCOPE: original causal source bytes")?;let new=n["source"].as_str().ok_or("E_SCOPE: candidate causal source bytes")?;if old==new{continue;}
  // Preserve all source identities, including explicit module and language;
  // a candidate changing inventory or module ownership is a separate plan.
  if !production(path)||o["module"]!=n["module"]||o["language"]!=n["language"]{return Ok(None);}
  let mut local=BTreeSet::new();let rows=proposal["sourceProposal"]["sourceEdits"].as_array().into_iter().flatten().chain(proposal["actualSourceTransaction"]["sourceEdits"].as_array().into_iter().flatten()).filter(|e|e["path"]==path.as_str());
  for row in rows{for key in ["primitiveOriginalPatches","exactOriginalArchitectureEdits","actualOriginalSourceBodyPatches","actualOriginalSourceReturnBoundaryDrafts"]{for patch in row[key].as_array().into_iter().flatten(){let Some(edit)=span_row(path,patch)else{return Ok(None);};local.insert(edit);}}}
  if proposal["sourceProposal"]["sourcePath"]==path.as_str(){if let Some(edit)=span_row(path,&proposal["sourceProposal"]["patch"]){local.insert(edit);}}
  if local.is_empty(){return Ok(None);}if apply(old,&local.iter().collect::<Vec<_>>())?!=new{return Err("E_INTEGRITY: original causal component exact patches do not reconstruct sealed candidate".into());}edits.extend(local);
 }
 Ok((!edits.is_empty()).then_some(edits))
}
fn combined(a:&Plan,z:&Plan)->Option<Plan>{
 if !a.members.is_disjoint(&z.members)||a.requirements.is_empty()||z.requirements.is_empty()||a.edits.iter().any(|e|z.edits.iter().any(|f|!e.compatible(f))){return None;}
 // Distinct original source changes may be complementary through a shared
 // goal or a causal caller chain. Require an independently implicated new
 // positive obligation on each side, or two disjoint actual declaration
 // sets directed at the same original goal. Same-body different hypotheses
 // remain alternatives, not merged just because byte ranges do not overlap.
 if !a.direct.is_disjoint(&z.direct){return None;}
 let novel_on_both=!a.requirements.is_subset(&z.requirements)&&!z.requirements.is_subset(&a.requirements);
 let connected=|x:&Plan,y:&Plan|x.proof.iter().any(|row|row["actualOriginalPotentiallyAffectedSourceDeclarations"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|id|y.direct.contains(id)));
 if !novel_on_both&&!connected(a,z)&&!connected(z,a){return None;}
 let mut plan=a.clone();plan.members.extend(&z.members);plan.edits.extend(z.edits.iter().cloned());plan.direct.extend(z.direct.iter().cloned());plan.requirements.extend(&z.requirements);plan.proof.extend(z.proof.iter().cloned());Some(plan)
}
fn plan_summary(plan:&Plan,labels:&[&str])->Value{json!({"actualOriginalSourceMechanisms":plan.members.iter().map(|i|labels[*i]).collect::<Vec<_>>(),"actualOriginalChangedDeclarations":plan.direct,"actualOriginalCausallyRelatedPositiveRequirementHypotheses":plan.requirements,"actualOriginalExactSourceEdits":plan.edits.iter().map(|e|e.row()).collect::<Vec<_>>(),"actualSourceReasoningAndConditionalConsequenceWitnesses":plan.proof.iter().map(|v|v.as_ref()).collect::<Vec<_>>(),"actualOriginalIndependentBehaviorEstablished":false,"actualCombinedSemanticCompatibilityEstablished":false})}
fn materialize(snapshot:&Value,original:&BTreeMap<String,&Value>,manifest:&[Value],pin:&str,objective:&str,plan:&Plan,labels:&[&str],roles:&SourceGraph,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let mut grouped=BTreeMap::<String,Vec<&Edit>>::new();for e in &plan.edits{grouped.entry(e.path.clone()).or_default().push(e.as_ref());}let mut candidate=snapshot.clone();let mut source_edits=Vec::new();for(path,edits)in grouped{if c.load(Ordering::Acquire){return Err("E_CANCELLED: combined original causal source transaction".into());}b.spend(1,edits.len()as u64)?;let old=original[&path]["source"].as_str().ok_or("E_SCOPE: combined exact original source bytes")?;let revised=apply(old,&edits)?;let row=candidate["files"].as_array_mut().ok_or("E_SCOPE: original repository files")?.iter_mut().find(|r|r["path"]==path).ok_or("E_INTEGRITY: original causal source target missing")?;row["source"]=json!(revised);row["sha256"]=json!(sha(&revised));if let Some(o)=row.as_object_mut(){o.remove("syntax");o.remove("ast");}source_edits.push(json!({"path":path,"beforeSha256":sha(old),"afterSha256":sha(&revised),"replacementSource":revised,"primitiveOriginalPatches":edits.iter().map(|e|e.row()).collect::<Vec<_>>()}));}
 let frozen=super::super::super::digest("control.original-causal-static-source-portfolio",&json!({"originalObjectiveSha256":sha(objective),"originalSnapshotDigest":pin,"sourceEdits":source_edits}))?;candidate["revision"]=json!(format!("isolated-original-causal-static-portfolio:{frozen}"));let(_,candidate_manifest,candidate_pin)=repository::snapshot_index_identity(&candidate,c)?;
 let unresolved=roles.requirements.iter().filter(|(id,_)|!plan.requirements.contains(id)).map(|(_,r)|*r).collect::<Vec<_>>();let related=plan_summary(plan,labels);let transaction=json!({"sourceEdits":source_edits,"originalSourceManifest":manifest,"candidateSourceManifest":candidate_manifest,"candidateDigest":frozen,"actualExactOriginalBytePreimagesAndRollbackVerified":true,"originalRepositoryWritten":false});
 let result=json!({"schema":"asterion.control.original-causal-static-source-portfolio-candidate/1","state":"native-original-causal-static-joint-source-candidate-unverified","originalObjective":objective,"originalSourceSnapshotDigest":pin,"candidateSourceSnapshotDigest":candidate_pin,"candidateSnapshot":candidate,"frozenCandidateDigest":frozen,"actualSourceTransaction":transaction,"sourceProposal":transaction,"actualOriginalSourceCausalMechanismComposition":related,"actualUnmappedOriginalRequirementHypotheses":unresolved,"unresolvedOriginalRequirements":roles.requirements.values().map(|r|json!({"actualOriginalRequirement":r,"actualOriginalSourceCausalHypothesisAvailable":r["sourceClauseId"].as_u64().is_some_and(|id|plan.requirements.contains(&id)),"actualOriginalIndependentMeaningAndBehaviorUnresolved":true})).collect::<Vec<_>>(),"actualOriginalWholeObjectiveAndConditionsRemainUnverified":true,"actualOriginalSourcePreimagesVerified":true,"actualNativeInterpreterExecutionRequired":false,"actualOriginalReturnValuesAndExternalEffectsUnverified":true,"actualHostCompilationEstablished":false,"actualIndependentOriginalMeaningEstablished":false,"actualIndependentOriginalBehaviorEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});b.memory(&result)?;Ok(result)
}
/// Every component is first reconstructed from exact original bytes. Rank
/// by actual positive requirement hypotheses and distinct source mechanism
/// coverage, not constructor priority or generated status. Secondary
/// compatible plans survive as exact source descriptors against the same
/// original pin; actual independent verification remains necessary.
pub(super) fn reconcile(snapshot:&Value,index:&Value,roles:&Value,requirement_graph:&Value,documentary:&Value,targets:&[(source_port_inventory::Declaration,Value,Vec<Value>)],objective:&str,alternatives:&[(&str,Option<&Value>)],b:&mut Budget,c:&AtomicBool)->Result<(Option<Value>,Value),String>{
 let(original,manifest,pin)=repository::snapshot_index_identity(snapshot,c)?;let graph=SourceGraph::new(index,roles,requirement_graph,documentary,targets,objective,b,c)?;let labels=alternatives.iter().map(|(label,_)|*label).collect::<Vec<_>>();let mut singles=Vec::<Plan>::new();let mut blocked=Vec::new();let mut reports=Vec::new();
 for(i,(label,candidate))in alternatives.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original causal source portfolio".into());}let Some(candidate)=candidate.filter(|v|v["candidateSnapshot"].is_object())else{continue;};
  let Some(edits)=edits_for(&original,candidate,c)?else{blocked.push(json!({"actualOriginalSourceMechanism":label,"actualExactAtomicSourceEditSetUnresolved":true}));continue;};let(direct,requirements,mut proof)=match b.investigation_slice((alternatives.len().saturating_sub(i)+1)as u64){Ok(mut child)=>{let actual=graph.effects(&edits,&mut child,c);b.settle_investigation(&child)?;match actual{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{blocked.push(json!({"actualOriginalSourceMechanism":label,"actualOriginalCausalSourceReasoningRequiresRenewedResources":e}));continue;},Err(e)=>return Err(e)}},Err(e)=>{blocked.push(json!({"actualOriginalSourceMechanism":label,"actualOriginalCausalSourceReasoningRequiresRenewedResources":e}));continue;}};
  // Retain exactly which original source evidence and construction method
  // produced the change, without treating that mechanism's internal claim
  // as proof of owner intent, or importing unrelated original outcomes.
  let original_mechanism_evidence=["actualConstructedSourceRoles","actualOriginalStaticCountermodelBodyDrafts","actualOriginalStaticReturnBoundaryDrafts","actualOriginalRequirementConnectionWitnesses","actualOriginalTypedDependencyRepairEvidence","actualOriginalSourceConditionalEffectReviewRequired"].into_iter().filter_map(|key|candidate.get(key).map(|v|(key,v))).collect::<BTreeMap<_,_>>();
  proof.push(json!({"actualOriginalSourceConstructor":label,"actualOriginalConstructorCandidateDigest":candidate.get("frozenCandidateDigest").or_else(||candidate["sourceProposal"].get("candidateDigest")),"actualOriginalConstructorSourceEvidence":original_mechanism_evidence,"actualOriginalConstructorPatchDigest":super::super::super::digest("control.original-causal-component-exact-source-edits",&json!(edits.iter().map(Edit::row).collect::<Vec<_>>()))?,"actualOriginalConstructorIndependentBehaviorEstablished":false}));
  let p=Plan{members:BTreeSet::from([i]),edits:edits.into_iter().map(std::sync::Arc::new).collect(),direct,requirements,proof:proof.into_iter().map(std::sync::Arc::new).collect()};reports.push(plan_summary(&p,&labels));if p.direct.is_empty()||p.requirements.is_empty(){blocked.push(json!({"actualOriginalSourceMechanism":label,"actualNoOriginalPositiveRequirementCausalAnchorEstablished":true}));}else{singles.push(p);}
 }
 let mut frontier=Vec::<Plan>::new();let mut conflict=Vec::new();let mut incomplete=false;let acquisition_incomplete=blocked.iter().any(|row|row["actualOriginalCausalSourceReasoningRequiresRenewedResources"].is_string());let mut frontier_bytes=0u64;
 fn descriptor_bytes(p:&Plan)->u64{(std::mem::size_of::<Plan>()as u64).saturating_add((p.members.len() as u64+p.direct.len() as u64+p.requirements.len() as u64+p.edits.len() as u64+p.proof.len() as u64).saturating_mul(96)).saturating_add(p.direct.iter().map(|s|s.len()as u64).sum::<u64>())}
 for single in &singles{let mut additions=vec![single.clone()];let mut bytes=descriptor_bytes(single);for existing in &frontier{if b.remaining_steps()==0||b.remaining_primitive()==0{incomplete=true;break;}b.spend(1,1)?;if let Some(joined)=combined(existing,single){bytes=bytes.saturating_add(descriptor_bytes(&joined));if frontier_bytes.saturating_add(bytes)>b.memory_limit()/8{incomplete=true;break;}additions.push(joined);}else{conflict.push(json!({"actualCompetingOriginalMechanismGroups":existing.members.iter().map(|i|labels[*i]).collect::<Vec<_>>(),"actualOtherOriginalMechanism":labels[*single.members.iter().next().unwrap()],"actualOriginalSourceBodyOrEditCompatibilityUnresolved":true}));}}
  frontier_bytes=frontier_bytes.saturating_add(bytes);frontier.extend(additions);if incomplete{break;}
 }
 let mut joined=frontier.into_iter().filter(|p|p.members.len()>1).collect::<Vec<_>>();joined.sort_by_key(|p|(std::cmp::Reverse(p.requirements.len()),std::cmp::Reverse(p.direct.len()),p.edits.len(),p.members.clone()));let mut known=BTreeSet::new();joined.retain(|p|known.insert(p.edits.clone()));
 let selected=if let Some(first)=joined.first(){if singles.iter().all(|one|(first.requirements.len(),first.direct.len())>(one.requirements.len(),one.direct.len()))&&b.remaining_steps()>=first.edits.len()as u64&&b.remaining_primitive()>=first.edits.len()as u64{Some(materialize(snapshot,&original,&manifest,&pin,objective,first,&labels,&graph,b,c)?)}else{None}}else{None};
 let mut competing=Vec::new();for plan in joined.iter().skip(usize::from(selected.is_some())){let row=plan_summary(plan,&labels);if b.memory(&json!([competing,row])).is_err(){incomplete=true;break;}competing.push(row);}
 let report=json!({"schema":"asterion.control.original-static-causal-source-understanding/1","originalObjectiveSha256":sha(objective),"originalSourceSnapshotDigest":pin,"actualIndependentStaticConstructorCausalHypotheses":reports,"actualCompetingCompatibleOriginalSourcePlans":competing,"actualCompetingOrConflictingOriginalSourcePlanHypotheses":conflict,"actualUnresolvedOriginalSourcePlanHypotheses":blocked,"actualCausalSourcePlanSearchIncomplete":incomplete||acquisition_incomplete,"actualSelectedOriginalCausalSourcePlanDigest":selected.as_ref().map(|v|&v["frozenCandidateDigest"]),"actualOriginalRequirementSourceRoleBindingHypotheses":graph.anchor_evidence.iter().map(|((role,id),w)|json!({"actualOriginalSourceRole":role,"actualOriginalRequirementId":id,"actualBindingHypotheses":w,"actualSelectedForCausalPlanning":graph.anchors.get(role).is_some_and(|ids|ids.contains(id))})).collect::<Vec<_>>(),"actualOriginalRequirementCausalScopeIsHypothetical":true,"actualWholeOriginalObjectiveUnderstandingEstablished":false,"actualOriginalBehaviorEstablished":false});b.memory(&report)?;Ok((selected,report))
}
