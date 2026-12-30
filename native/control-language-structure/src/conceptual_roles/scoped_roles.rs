//! Shared exact-source structural scope graph. All links reflect a single
//! predicted dependency analysis; their logical readings remain candidates.
//! Neither grammatical attachment nor source order establishes causality,
//! proposition truth, participant identity or action authority.
use super::*;
fn id(v:&Value)->Option<u64>{v["id"].as_u64()}
fn rel(v:&Value)->&str{v["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn tag(v:&Value)->&str{v["tag"].as_str().unwrap_or("")}
fn pos(v:&Value)->&str{v["partOfSpeech"].as_str().unwrap_or("")}
fn is_frame(v:&Value)->bool{matches!(pos(v),"VERB"|"AUX"|"ADJ"|"NOUN"|"PROPN")&&(v["head"]==0||matches!(rel(v),"advcl"|"ccomp"|"xcomp"|"acl"|"csubj"|"parataxis"|"conj"))}
fn witness(n:&Value,text:&str,offset:u64)->Option<Value>{let a=n["byteSpan"][0].as_u64()?;let b=n["byteSpan"][1].as_u64()?;if a>=b{return None;}let raw=text.get(a as usize..b as usize)?;if n["surface"].as_str()!=Some(raw){return None;}Some(json!({"tokenId":id(n)?,"originalSpan":[a.checked_add(offset)?,b.checked_add(offset)?],"originalText":raw,"predictedMorphology":tag(n),"predictedPartOfSpeech":pos(n),"predictedDependencyRole":n["relation"],"predictedParent":n["head"]}))}
fn family(n:&Value)->Vec<&'static str>{let t=tag(n);let r=rel(n);let p=pos(n);let mut out=vec![];
 if t.contains("Polarity=Neg"){out.push("negative-polarity");}
 if t.contains("PronType=Tot"){out.push("universal-quantifier");}if t.contains("PronType=Neg"){out.push("negative-quantifier");}if t.contains("PronType=Ind")&&matches!(p,"DET"|"PRON"){out.push("indefinite-quantifier-or-reference");}
 if p=="NUM"||t.contains("NumType=")||r=="nummod"{out.push("quantity");}
 if t.contains("PronType=Int"){out.push("interrogative");}
 if t.contains("PronType=Dem")||t.contains("PronType=Prs")&&t.contains("Person=3")||t.contains("Poss=Yes"){out.push("reference");}
 if t.contains("Mood=Cnd"){out.push("conditional-mood");}
 if t.contains("VerbType=Mod")||matches!(r,"aux"|"cop"){out.push("modal-or-auxiliary");}
 if r=="mark"{out.push("subordinate-marker");}
 if r=="cc"{out.push("coordination-marker");}out
}
fn ascend(start:u64,by_id:&BTreeMap<u64,&Value>,frames:&BTreeSet<u64>)->(Vec<u64>,Option<u64>){let mut seen=BTreeSet::new();let mut path=vec![];let mut at=start;
 while at>0&&seen.insert(at){path.push(at);if frames.contains(&at){return(path,Some(at));}let Some(n)=by_id.get(&at)else{break;};at=n["head"].as_u64().unwrap_or(0);}
 (path,None)
}
/// Index the actual nearest clause and its direct argument branch once for
/// every source token. A direct argument's full original token membership
/// does not require materializing every ancestor path for every token. Exact
/// operator and inter-clause witnesses still reconstruct their actual path.
fn clause_assignments(nodes:&BTreeMap<u64,&Value>,frames:&BTreeSet<u64>)->BTreeMap<u64,(Option<u64>,Option<u64>)>{
 let mut memo=BTreeMap::<u64,(Option<u64>,Option<u64>)>::new();for &frame in frames{memo.insert(frame,(Some(frame),None));}
 for &start in nodes.keys(){if memo.contains_key(&start){continue;}let mut active=BTreeSet::new();let mut path=Vec::new();let mut at=start;
  let (owner,mut branch)=loop{if let Some(row)=memo.get(&at).copied(){break row;}if at==0||!active.insert(at){break(None,None);}let Some(node)=nodes.get(&at)else{break(None,None);};path.push(at);at=node["head"].as_u64().unwrap_or(0);};
  while let Some(node)=path.pop(){if owner.is_some()&&branch.is_none(){branch=Some(node);}if owner.is_none(){branch=None;}memo.insert(node,(owner,branch));}
 }
 memo
}

/// Original grammatical operator meanings where the operator is an actual
/// subordinate marker in this graph. Ambiguous grammatical forms retain
/// their independent alternatives. These aren't domain vocabulary or
/// inferred truth; specialized semantic routes must resolve their scope.
pub(super) fn subordinate_candidates(language:&str,marker:&Value,modified:bool)->Vec<&'static str>{
 if rel(marker)!="mark"||!matches!(pos(marker),"SCONJ"|"ADP"|"ADV"|"PART"){return vec![];}
 let text=marker["surface"].as_str().unwrap_or("").to_lowercase();
 match(language,text.as_str(),modified){
  ("en","if",false)|("fr","si",false)|("de","falls",false)=>vec!["conditional-trigger"],
  ("en","if",true)=>vec!["conditional-trigger","necessary-condition"],
  ("en","unless",false)=>vec!["exception-condition"],
  ("en","when",false)|("fr","quand",false)|("de","sobald",false)=>vec!["temporal-association","conditional-trigger"],
  ("de","wenn",false)=>vec!["conditional-trigger","temporal-association"],
  ("en","before",false)|("fr","avant",false)|("de","bevor",false)=>vec!["main-before-subordinate"],
  ("en","after",false)|("fr","après",false)|("de","nachdem",false)=>vec!["subordinate-before-main"],
  ("en","because",false)|("fr","car",false)|("de","weil",false)=>vec!["subordinate-reported-explanation"],
  ("en","while",false)|("de","während",false)=>vec!["temporal-overlap"],
  ("en","although",false)|("en","though",false)|("de","obwohl",false)=>vec!["reported-contrast"],
  ("en","since",false)|("en","as",false)|("de","da",false)=>vec!["subordinate-reported-explanation","temporal-association"],
  _=>vec!["unclassified-subordinate-scope"],
 }
}
pub(super) fn project(model:&StructureModel,graph:&Value,text:&str,offset:u64)->Result<Value>{
 let nodes=graph["tokens"].as_array().ok_or("E_SCOPE: original structural role graph")?;
 let mut by_id=BTreeMap::<u64,&Value>::new();let mut pins=BTreeMap::<u64,Value>::new();
 for n in nodes{let i=id(n).filter(|i|*i!=0).ok_or("E_SCOPE: original token identity")?;let pin=witness(n,text,offset).ok_or("E_SCOPE: exact source token span")?;if by_id.insert(i,n).is_some(){return Err("E_SCOPE: duplicate original token identity".into());}pins.insert(i,pin);}
 let mut child_ids=BTreeMap::<u64,Vec<u64>>::new();for (&i,n) in &by_id{child_ids.entry(n["head"].as_u64().unwrap_or(0)).or_default().push(i);}
 let mut frames=graph["frames"].as_array().into_iter().flatten().filter_map(|f|f["head"].as_u64()).filter(|i|by_id.contains_key(i)).collect::<BTreeSet<_>>();
 // A nominal coordination does not introduce an event frame merely by
 // sharing a dependency label. Only additional clause-shaped predictions.
 frames.extend(nodes.iter().filter(|n|is_frame(n)&&(!matches!(rel(n),"conj")||matches!(pos(n),"VERB"|"AUX")||id(n).and_then(|i|child_ids.get(&i)).is_some_and(|ids|ids.iter().any(|i|matches!(rel(by_id[i]),"cop"|"nsubj"|"csubj"))))).filter_map(id));
 let assignments=clause_assignments(&by_id,&frames);
 let mut by_owner=BTreeMap::<u64,Vec<u64>>::new();let mut by_path=BTreeMap::<(u64,u64),Vec<u64>>::new();
 for (&i,(owner,branch)) in &assignments{if let Some(clause)=owner{by_owner.entry(*clause).or_default().push(i);if let Some(head)=branch{by_path.entry((*clause,*head)).or_default().push(i);}}}
 let mut clauses=vec![];let mut edges=vec![];let mut operators=vec![];let mut unassigned=vec![];
 for (&i,n) in &by_id{let (owner,_)=assignments[&i];if owner.is_none(){unassigned.push(pins[&i].clone());}
  let kinds=family(n);if !kinds.is_empty(){let (path,_)=ascend(i,&by_id,&frames);
   let parent=n["head"].as_u64().unwrap_or(0);let immediate=by_id.get(&parent).copied();let attachment=if rel(n)=="mark"{"subordinate-clause-marker"}else if rel(n)=="cc"{"coordinate-marker"}else if kinds.contains(&"negative-quantifier")||kinds.contains(&"universal-quantifier")||matches!(rel(n),"det"|"nummod"){"nominal-restriction"}else if immediate.is_some_and(|p|matches!(pos(p),"AUX"|"VERB")){"predicate-or-auxiliary"}else{"unresolved-local-attachment"};
   operators.push(json!({"originalOperator":pins[&i],"candidateOperatorFamilies":kinds,"immediateSourceAttachment":pins.get(&parent),"nearestClauseTokenId":owner,"attachmentPathTokenIds":path,"scopeKindCandidate":attachment,"semanticScopeNotEstablished":true,"mayNotPropagateAcrossSiblingClauses":true}));
  }
 }
 for root in &frames{let n=by_id[root];let parent=n["head"].as_u64().unwrap_or(0);let (parent_path,parent_scope)=ascend(parent,&by_id,&frames);
  let local=by_owner.get(root).cloned().unwrap_or_default();
  let direct=child_ids.get(root).into_iter().flatten().map(|i|by_id[i]).collect::<Vec<_>>();
  let roles=direct.iter().filter(|q|matches!(rel(q),"nsubj"|"csubj"|"obj"|"iobj"|"obl"|"ccomp"|"xcomp"|"acl")).filter_map(|q|id(q).map(|i|json!({"actualRoleHead":pins[&i],"independentEmbeddedClause":frames.contains(&i),"sourceRoleScopeTokenIds":by_path.get(&(*root,i)).cloned().unwrap_or_else(||vec![i]),"sourceParticipantIdentityEstablished":false}))).collect::<Vec<_>>();
  let own_subject=direct.iter().any(|q|matches!(rel(q),"nsubj"|"csubj"));
  let controller_candidates=if rel(n)=="xcomp"&&!own_subject{parent_scope.map(|p|child_ids.get(&p).into_iter().flatten().filter(|i|matches!(rel(by_id[*i]),"nsubj"|"obj"|"iobj")).map(|i|pins[i].clone()).collect::<Vec<_>>()).unwrap_or_default()}else{vec![]};
  let direct_markers=direct.iter().filter(|q|matches!(rel(q),"mark"|"cc")).filter_map(|q|id(q).map(|i|{let modifiers=child_ids.get(&i).into_iter().flatten().map(|k|pins[k].clone()).collect::<Vec<_>>();json!({"originalMarker":pins[&i],"originalMarkerModifiers":modifiers,"candidateOperatorMeanings":if rel(q)=="mark"{subordinate_candidates(&model.language,q,!modifiers.is_empty())}else{vec!["coordination-scope-unresolved"]}})})).collect::<Vec<_>>();
  clauses.push(json!({"clauseTokenId":root,"predicate":pins[root],"ownedSourceTokenIds":local,"argumentRoleWitnesses":roles,"possibleImplicitControllerSourceRoles":controller_candidates,"controllerIdentityNotAssumed":true,"localOperatorWitnesses":operators.iter().filter(|q|q["nearestClauseTokenId"].as_u64()==Some(*root)).collect::<Vec<_>>(),"originalClauseMarkers":direct_markers,"hasIndependentSubject":own_subject,"semanticAdmissionRequired":true}));
  if let Some(p)=parent_scope.filter(|p|p!=root){edges.push(json!({"parentClauseTokenId":p,"childClauseTokenId":root,"actualPredictedAttachment":n["relation"],"attachmentPathTokenIds":parent_path,"originalEmbeddedClausePredicate":pins[root],"originalOperatorMarkers":direct_markers,"possibleSharedScopeAcrossCoordination":rel(n)=="conj","logicalCausalRelationEstablished":false,"crossClauseNegationNotPropagated":true}));}
 }
 // Keep independent interrogative occurrences even when expensive
 // lexical/operator interpretation is not yet available. Their original
 // role scopes and unresolved context travel through the ordinary source
 // contract rather than being dropped by a recognized neighboring clause.
 let demand_skeleton=operators.iter().filter(|q|q["candidateOperatorFamilies"].as_array().is_some_and(|v|v.iter().any(|x|x=="interrogative"))).map(|q|json!({"actualOriginalDemandOccurrence":q["originalOperator"],"actualNearestOriginalClauseTokenId":q["nearestClauseTokenId"],"actualOriginalDemandAttachmentPath":q["attachmentPathTokenIds"],"actualPriorObjectiveReferenceMayBeRequired":q["nearestClauseTokenId"].is_null(),"actualDemandSemanticTypeStillUnresolved":true,"actualDemandAnswerNotEstablished":true})).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.original-scoped-role-graph/1","sourceStructureRevision":model.revision,"sourceLanguage":model.language,"originalSourceSha256":hash(text.as_bytes()),"originalSourceOffset":offset,"originalSourceTokens":pins.into_values().collect::<Vec<_>>(),"clauses":clauses,"scopeEdges":edges,"operatorWitnesses":operators,"actualStructuralDemandSkeleton":demand_skeleton,"unassignedOriginalTokens":unassigned,"exactTokenWitnessesPreserved":true,"semanticScopeEstablished":false,"sourceOrderNotEventChronology":true,"externalEffectsAuthorized":false}))
}
