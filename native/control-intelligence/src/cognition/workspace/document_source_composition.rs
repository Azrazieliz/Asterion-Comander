//! Bounded forward composition of exact source-grounded premises and rules.
//! The proof DAG is separate from world knowledge. Current direct user claims
//! can establish or oppose a prerequisite, but never silently overwrite an
//! attributed document claim. Neither causal identification nor chronology
//! follows from the order of ordinary conversational turns.
use super::*;
const MAX_NODES:usize=96;
const MAX_JOIN:usize=1536;
const MAX_DEPTH:usize=6;
const FIELD:&str="sourceDocumentConditionalDiscourse";
#[derive(Clone)]
struct Node{atom:Atom,roots:BTreeSet<String>,parents:Vec<usize>,rule:Option<usize>,leaf:Value,depth:usize}
struct RuleRow{premises:Vec<Atom>,conclusion:Atom,receipt:Value}
fn receipt_key(receipt:&Value)->String{json!([receipt["actualOriginalSourceRoot"],receipt["actualOriginalSourceSha256"],receipt["exactOriginalClauseByteSpan"],receipt["exactOriginalClauseSha256"]]).to_string()}
fn receipt_valid(receipt:&Value,docs:&Value)->bool{
 let Some((a,b))=receipt["exactOriginalClauseByteSpan"][0].as_u64().zip(receipt["exactOriginalClauseByteSpan"][1].as_u64())else{return false;};
 let Some(raw)=receipt["exactOriginalClauseText"].as_str()else{return false;};
 let read=&receipt["actualIndependentNativeSemanticReading"];
 receipt["exactOriginalClauseSha256"]==sha(raw)&&receipt["sourceMeaningState"]=="conditional-native-reading"&&receipt["externalEffectsAuthorized"]==false&&read["externalEffectsAuthorized"]==false&&read["actualSource"]==receipt["actualOriginalSourceRoot"]&&docs.as_array().into_iter().flatten().any(|d|d["sourceId"]==receipt["actualOriginalSourceRoot"]&&d["sourceSha256"]==receipt["actualOriginalSourceSha256"]&&d["sourceScopeDigest"]==receipt["actualOriginalSourceScopeDigest"]&&d["originalText"].as_str().and_then(|t|t.get(a as usize..b as usize))==Some(raw))
}
/// Retain only exact source receipts, not derived claims, and only while the
/// current reviewed source grant independently contains the same bytes.
pub(super) fn retain(s:&mut Interaction,composition:&Value){
 let v=&composition["revalidatedOriginalClauseReceipts"];if !v.is_array(){return;}
 if !s.discourse.is_object(){s.discourse=json!({});}
 s.discourse[FIELD]=json!({"schema":"asterion.control.source-document-conditional-discourse/1","originalRequestSource":s.source,"receipts":v,"languageModelRevision":s.model["revision"],"sourcePermissionNotInferredFromHistory":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
}
fn original_pin(receipt:&Value)->Value{json!({"actualOriginalSourceRoot":receipt["actualOriginalSourceRoot"],"actualOriginalSourceSha256":receipt["actualOriginalSourceSha256"],"actualOriginalSourceScopeDigest":receipt["actualOriginalSourceScopeDigest"],"exactOriginalClauseByteSpan":receipt["exactOriginalClauseByteSpan"],"exactOriginalClauseSha256":receipt["exactOriginalClauseSha256"]})}
fn owner_leaf(s:&Interaction,atom:&Atom,roots:&[String],id:&str)->Value{json!({"actualCurrentOwnerFactId":id,"atom":atom,"sourceRoots":roots,"actualCurrentKnowledgeRevision":s.knowledge.revision,"directOwnerEvidenceNotDocumentStatement":true})}
fn has_ancestor(nodes:&[Node],ids:&[usize],atom:&Atom)->bool{
 let mut stack=ids.to_vec();let mut seen=BTreeSet::new();
 while let Some(i)=stack.pop(){if !seen.insert(i){continue;}if nodes[i].atom==*atom{return true;}stack.extend(nodes[i].parents.iter().copied());}false
}
fn proof_nodes(nodes:&[Node],target:usize)->BTreeSet<usize>{let mut out=BTreeSet::new();let mut pending=vec![target];while let Some(i)=pending.pop(){if out.insert(i){pending.extend(nodes[i].parents.iter().copied());}}out}
fn temporal_paths(nodes:&[Node],current:&BTreeSet<String>,c:&AtomicBool)->Result<Vec<Value>,String>{
 let edges=nodes.iter().enumerate().filter(|(_,n)|n.rule.is_none()&&!n.atom.negative&&n.atom.predicate=="event_before"&&n.atom.arguments.len()==2&&n.atom.arguments.iter().all(|v|v.as_str().is_some_and(|id|id.starts_with("event:")))).map(|(i,_)|i).collect::<Vec<_>>();
 let mut paths=Vec::<Vec<usize>>::new();for i in &edges{paths.push(vec![*i]);}
 let mut cursor=0;let mut result=vec![];let mut seen=BTreeSet::new();
 while cursor<paths.len()&&paths.len()<128&&result.len()<12{stop(c)?;let path=paths[cursor].clone();cursor+=1;let first=&nodes[path[0]].atom;let last=&nodes[*path.last().unwrap()].atom;
  if path.len()>1&&first.arguments[0]!=last.arguments[1]&&path.iter().any(|i|current.contains(&receipt_key(&nodes[*i].leaf))){
   let key=json!([first.arguments[0],last.arguments[1],path]).to_string();if seen.insert(key){
    let contrary=path.iter().any(|i|nodes.iter().any(|r|r.atom==nodes[*i].atom.opposite()||r.atom.predicate=="event_before"&&!r.atom.negative&&r.atom.arguments==vec![nodes[*i].atom.arguments[1].clone(),nodes[*i].atom.arguments[0].clone()]))||nodes.iter().any(|r|r.atom.predicate=="event_before"&&!r.atom.negative&&r.atom.arguments==vec![last.arguments[1].clone(),first.arguments[0].clone()]);
    let roots=path.iter().flat_map(|i|nodes[*i].roots.iter().cloned()).collect::<BTreeSet<_>>();
    result.push(json!({"earlierSourceScopedEvent":first.arguments[0],"laterSourceScopedEvent":last.arguments[1],"strictTemporalSourceSteps":path.iter().map(|i|json!({"atom":nodes[*i].atom,"originalSourceReceipt":original_pin(&nodes[*i].leaf)})).collect::<Vec<_>>(),"sourceRoots":roots,"exactEventIdentityRequired":true,"contraryOrderingEvidence":contrary,"causalIdentificationEstablished":false,"actualOccurrenceEstablished":false}));
   }
  }
  if path.len()>=MAX_DEPTH{continue;}for i in &edges{if path.contains(i)||nodes[*i].atom.arguments[0]!=last.arguments[1]||path.iter().any(|j|nodes[*j].atom.arguments[0]==nodes[*i].atom.arguments[1]){continue;}let mut p=path.clone();p.push(*i);paths.push(p);if paths.len()>=128{break;}}
 }
 Ok(result)
}
// A process description may establish conditional transitions without
// supplying any observed occurrence. Compose universally scoped rules through
// a most-general unifier; every remaining side premise stays in the result.
// This is forward entailment under assumptions, never a converse or a claim
// that the resulting requirements are necessary or sufficient in the world.
#[derive(Clone)]
struct ConditionalChain { premises:Vec<Atom>, conclusion:Atom, steps:Vec<usize>, witnesses:Vec<Value> }
fn vars(atoms:&[Atom])->BTreeSet<String>{atoms.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect()}
fn renamed(r:&RuleRow,step:usize)->Result<(Vec<Atom>,Atom),String>{
 let mut all=r.premises.clone();all.push(r.conclusion.clone());
 let names=vars(&all);let mut prefix=format!("source_rule_scope_{step}_");while names.iter().any(|name|name.starts_with(&prefix)){prefix.push('_');}let map=names.into_iter().enumerate().map(|(i,name)|(name,json!({"var":format!("{prefix}{i}")}))).collect::<Bindings>();
 Ok((r.premises.iter().map(|a|semantic::substitute_atom(a,&map)).collect::<Result<_,_>>()?,semantic::substitute_atom(&r.conclusion,&map)?))
}
fn range_restricted(premises:&[Atom],conclusion:&Atom)->bool {
 !premises.is_empty()&&premises.len()<=12&&vars(std::slice::from_ref(conclusion)).is_subset(&vars(premises))
}
fn conditional_chains(rules:&[RuleRow],nodes:&[Node],current:&BTreeSet<String>,c:&AtomicBool)->Result<(Vec<Value>,bool),String>{
 let mut frontier=vec![];let mut result=vec![];let mut seen=BTreeSet::new();let mut bounded=false;let mut work=0usize;
 for (i,r) in rules.iter().enumerate(){if !range_restricted(&r.premises,&r.conclusion){continue;}let (premises,conclusion)=renamed(r,0)?;frontier.push(ConditionalChain{premises,conclusion,steps:vec![i],witnesses:vec![]});}
 let mut cursor=0;
 'search:while cursor<frontier.len(){stop(c)?;let chain=frontier[cursor].clone();cursor+=1;
  if chain.steps.len()>=MAX_DEPTH{bounded=true;continue;}
  for (ri,rule) in rules.iter().enumerate(){if chain.steps.contains(&ri)||!range_restricted(&rule.premises,&rule.conclusion){continue;}
   let (next_pre,next_conclusion)=renamed(rule,chain.steps.len())?;
   for (pi,premise) in next_pre.iter().enumerate(){if work>=MAX_JOIN||frontier.len()>=MAX_NODES||result.len()>=24{bounded=true;break 'search;}work+=1;
    let mut binding=Bindings::new();if !semantic::unify_atom(&chain.conclusion,premise,&mut binding)?{continue;}
    let mut premises=chain.premises.iter().chain(next_pre.iter().enumerate().filter(|(i,_)|*i!=pi).map(|(_,a)|a)).map(|a|semantic::substitute_atom(a,&binding)).collect::<Result<Vec<_>,_>>()?;
    premises.sort_by_key(Atom::key);premises.dedup();let conclusion=semantic::substitute_atom(&next_conclusion,&binding)?;
    if !range_restricted(&premises,&conclusion)||premises.contains(&conclusion)||premises.iter().any(|a|premises.contains(&a.opposite())){continue;}
    let mut steps=chain.steps.clone();steps.push(ri);let mut witnesses=chain.witnesses.clone();witnesses.push(json!({"consumedIntermediateSourceConclusion":semantic::substitute_atom(&chain.conclusion,&binding)?,"matchedNextPremise":semantic::substitute_atom(premise,&binding)?,"upstreamRuleIndexes":chain.steps,"downstreamRuleIndex":ri,"downstreamPremiseIndex":pi,"actualJointUnifier":binding}));
    let key=json!([premises,conclusion,steps]).to_string();if !seen.insert(key){continue;}
    if steps.iter().any(|i|current.contains(&receipt_key(&rules[*i].receipt))){
     let ground=premises.iter().chain(std::iter::once(&conclusion)).all(|a|a.validate(true).is_ok());
     let contrary=if ground{premises.iter().chain(std::iter::once(&conclusion)).any(|a|nodes.iter().any(|n|n.atom==a.opposite()))}else{false};
     let roots=steps.iter().filter_map(|i|rules[*i].receipt["actualOriginalSourceRoot"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
     result.push(json!({"conditionalPremises":premises,"conditionalConclusion":conclusion,"actualSourceRuleSequence":steps.iter().map(|i|original_pin(&rules[*i].receipt)).collect::<Vec<_>>(),"actualIntermediateUnificationWitnesses":witnesses,"sourceRoots":roots,"actualChainDepth":steps.len(),"allRemainingSidePremisesRetained":true,"rangeRestricted":true,"groundExpression":ground,"exactGroundContraryEvidence":contrary,"premiseObservationNotEstablishedByRuleComposition":true,"worldFactsAsserted":false,"necessityOrCausalIdentificationEstablished":false}));
    }
    frontier.push(ConditionalChain{premises,conclusion,steps,witnesses});
   }
  }
 }
 result.sort_by_key(|r|(std::cmp::Reverse(r["actualChainDepth"].as_u64().unwrap_or(0)),r["conditionalConclusion"].to_string()));Ok((result,bounded))
}
/// Natural realization follows exact native atom replay, not arbitrary
/// excerpt paraphrase. A variable-bearing relation or unrenderable argument
/// remains in the structured proof rather than inventing a readable entity.
#[path="document_attributed_scope.rs"]mod attributed_scope;
pub(super) fn acquire_attributed_scope(raw:&str,root:&str,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{attributed_scope::acquire(raw,root,memory,c)}
pub(super) fn circumstance_assessment(s:&Interaction,composition:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{attributed_scope::circumstance_assessment(s,composition,grant,c)}
pub(super) fn realize_source_conditionals(s:&Interaction,composition:&Value,grant:&Value,c:&AtomicBool)->Result<Vec<String>,String>{
 let computed;let assessment=if composition["actualCurrentQuestionCircumstanceAssessment"].is_object(){&composition["actualCurrentQuestionCircumstanceAssessment"]}else{computed=circumstance_assessment(s,composition,grant,c)?;&computed};let mut output=attributed_scope::realize_circumstance(assessment);if output.is_empty(){output.extend(attributed_scope::realize(composition,&s.language));}let mut seen=BTreeSet::new();let lang=s.language.as_str();
 for chain in composition["actualUnobservedSourceConditionalChains"].as_array().into_iter().flatten().filter(|r|r["groundExpression"]==true).take(4){
  stop(c)?;let Some(pre)=chain["conditionalPremises"].as_array()else{continue;};if pre.is_empty()||pre.len()>5||chain["exactGroundContraryEvidence"]==true{continue;}
  let key=json!([pre,chain["conditionalConclusion"]]).to_string();if !seen.insert(key){continue;}
  let mut parts=vec![];for atom in pre{let Some(text)=dialogue::realize_document_conclusion(s,atom,grant,c)?else{break;};parts.push(text.trim().trim_end_matches(['.','。']).to_owned());}
  if parts.len()!=pre.len(){continue;}let Some(end)=dialogue::realize_document_conclusion(s,&chain["conditionalConclusion"],grant,c)?else{continue;};let end=end.trim().trim_end_matches(['.','。']);
  let conjunction=match lang{"fr"=>" et ","de"=>" und ","ja"=>"、かつ ",_=>" and "};let antecedent=parts.join(conjunction);
  output.push(match lang{"fr"=>format!("En combinant les règles des sources : si {antecedent}, alors {end} (conditions non vérifiées ici)."),"de"=>format!("Aus den Quellenregeln folgt: Wenn {antecedent}, dann {end} (Voraussetzungen hier nicht überprüft)."),"ja"=>format!("資料の規則を組み合わせると、{antecedent}なら、{end}となります（前提は未確認です）。"),_=>format!("Combining the source rules: if {antecedent}, then {end}. The prerequisites have not been independently verified here.")});if output.len()>=2{break;}
 }
 Ok(output)
}
pub(super) fn compose(s:&Interaction,receipts:&BTreeMap<String,Value>,c:&AtomicBool)->Result<Value,String>{
 let docs=s.evidence.explanatory_prose_documents()?;let mut selected=BTreeMap::new();
 for receipt in receipts.values(){if receipt_valid(receipt,&docs){selected.insert(receipt_key(receipt),receipt.clone());}}
 let current_keys=selected.keys().cloned().collect::<BTreeSet<_>>();let previous=&s.discourse[FIELD];
 // Prior language interpretations are reusable only with identical native
 // source model revision and exact currently authorized source content.
 if previous["schema"]=="asterion.control.source-document-conditional-discourse/1"&&previous["languageModelRevision"]==s.model["revision"]{
  for receipt in previous["receipts"].as_array().into_iter().flatten().take(12){if selected.len()>=16{break;}if receipt_valid(receipt,&docs){selected.entry(receipt_key(receipt)).or_insert_with(||receipt.clone());}}
 }
 let mut nodes=Vec::<Node>::new();let mut rules=Vec::<RuleRow>::new();let mut persisted=vec![];let mut attributed=vec![];let mut receipt_bytes=0usize;
 for receipt in selected.into_values(){stop(c)?;let cost=serde_json::to_vec(&receipt).map_err(|e|e.to_string())?.len();if cost>64<<10||receipt_bytes.saturating_add(cost)>192<<10{continue;}receipt_bytes+=cost;persisted.push(receipt.clone());let Some(root)=receipt["actualOriginalSourceRoot"].as_str()else{continue;};let m=&receipt["actualIndependentNativeSemanticReading"]["meaning"];if m["act"]=="source-attributed-operator-scope"{attributed.push(json!({"originalSourceReceipt":original_pin(&receipt),"exactSourceOperatorScope":m}));continue;}
  if m["act"]=="assert"{for atom in m["atoms"].as_array().into_iter().flatten().filter_map(|v|decode::<Atom>(v,"original source assertion").ok()).filter(|a|a.validate(true).is_ok()).take(16){if nodes.len()>=MAX_NODES/2{break;}nodes.push(Node{atom,roots:BTreeSet::from([root.into()]),parents:vec![],rule:None,leaf:receipt.clone(),depth:0});}}
  if m["act"]=="rule"{if let(Ok(premises),Ok(conclusion))=(decode::<Vec<Atom>>(&m["premises"],"original conditional premises"),decode::<Atom>(&m["conclusion"],"original conditional conclusion")){if !premises.is_empty()&&premises.len()<=8&&premises.iter().all(|a|a.validate(false).is_ok())&&conclusion.validate(false).is_ok()&&rules.len()<24{rules.push(RuleRow{premises,conclusion,receipt});}}}
 }
 // Owner evidence is projected only by exact rule/statement signature.
 // Current native store supplies the surviving source roots after revisions.
 let keys=rules.iter().flat_map(|r|r.premises.iter().chain(std::iter::once(&r.conclusion))).chain(nodes.iter().map(|n|&n.atom)).map(|a|(a.predicate.clone(),a.arguments.len())).collect::<BTreeSet<_>>();
 let mut owner_seen=BTreeSet::new();
 for f in s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)&&!f.sources.is_empty()&&f.sources.iter().all(|id|registered_utterance(id))&&keys.contains(&(f.atom.predicate.clone(),f.atom.arguments.len()))).take(32){
  if nodes.len()>=MAX_NODES/2||f.atom.validate(true).is_err(){break;}if !owner_seen.insert(json!([f.atom,f.sources]).to_string()){continue;}
  nodes.push(Node{atom:f.atom.clone(),roots:f.sources.iter().cloned().collect(),parents:vec![],rule:None,leaf:owner_leaf(s,&f.atom,&f.sources,&f.id),depth:0});
 }
 let mut seen=BTreeSet::new();let mut attempts=0usize;let mut bounded=false;let mut derived=vec![];
 for _ in 0..MAX_DEPTH{
  let before=nodes.len();
  'rules:for (ri,r) in rules.iter().enumerate(){stop(c)?;let mut joins=vec![(Bindings::new(),Vec::<usize>::new())];
   for premise in &r.premises{let mut next=vec![];for (binding,parents) in joins{for (i,n) in nodes.iter().enumerate(){if n.atom.predicate!=premise.predicate||n.atom.arguments.len()!=premise.arguments.len()||n.atom.negative!=premise.negative{continue;}if attempts>=MAX_JOIN{bounded=true;break 'rules;}attempts+=1;let mut b=binding.clone();if semantic::unify_atom(premise,&n.atom,&mut b)?{let mut p=parents.clone();p.push(i);next.push((b,p));if next.len()>=24{bounded=true;break;}}}if next.len()>=24{break;}}joins=next;if joins.is_empty(){break;}}
   for (binding,parents) in joins{if nodes.len()>=MAX_NODES{bounded=true;break 'rules;}let atom=semantic::substitute_atom(&r.conclusion,&binding)?;if atom.validate(true).is_err()||has_ancestor(&nodes,&parents,&atom){continue;}let depth=parents.iter().map(|i|nodes[*i].depth).max().unwrap_or(0)+1;if depth>MAX_DEPTH{bounded=true;continue;}
    let mut roots=parents.iter().flat_map(|i|nodes[*i].roots.iter().cloned()).collect::<BTreeSet<_>>();if let Some(root)=r.receipt["actualOriginalSourceRoot"].as_str(){roots.insert(root.into());}
    let mut ps=parents.clone();ps.sort_unstable();ps.dedup();let key=json!([atom,ri,ps]).to_string();if !seen.insert(key){continue;}
    let i=nodes.len();nodes.push(Node{atom,roots,parents,rule:Some(ri),leaf:Value::Null,depth});derived.push((i,binding));
   }
  }
  if before==nodes.len()||attempts>=MAX_JOIN||nodes.len()>=MAX_NODES{break;}
 }
 let mut implications=vec![];let mut unresolved=vec![];
 // Conflict is tested after all derivations, including opposite conclusions
 // and every transitive premise, so late alternatives invalidate no evidence.
 let opposites=nodes.iter().map(|n|n.atom.key()).collect::<BTreeSet<_>>();
 derived.sort_by_key(|(i,_)|(std::cmp::Reverse(nodes[*i].depth),*i));
 for(i,binding) in derived.into_iter().take(12){let n=&nodes[i];let indices=proof_nodes(&nodes,i);let contrary=indices.iter().any(|j|opposites.contains(&nodes[*j].atom.opposite().key()));
  if !indices.iter().any(|j|{let v=&nodes[*j];current_keys.contains(&receipt_key(&v.leaf))||v.rule.is_some_and(|r|current_keys.contains(&receipt_key(&rules[r].receipt)))}){continue;}
  let proof=indices.iter().map(|j|{let v=&nodes[*j];json!({"node":j,"atom":v.atom,"parents":v.parents,"originalSourceRuleReceipt":v.rule.map(|r|original_pin(&rules[r].receipt)),"exactSourceOrCurrentOwnerReceipt":if v.leaf["actualOriginalSourceRoot"].is_string(){original_pin(&v.leaf)}else{v.leaf.clone()},"sourceRoots":v.roots,"contraryEvidencePresent":opposites.contains(&v.atom.opposite().key())})}).collect::<Vec<_>>();
  let r=&rules[n.rule.unwrap()];
  implications.push(json!({"conditionalConclusion":n.atom,"actualGroundedSourcePremises":n.parents.iter().map(|p|json!({"atom":nodes[*p].atom,"proofNode":p})).collect::<Vec<_>>(),"originalSourceRuleReceipt":original_pin(&r.receipt),"actualJointSourceBinding":binding,"actualSourcePrerequisiteProofGraph":proof,"actualChainDepth":n.depth,"sourceRoots":n.roots,"crossSourceConditionalImplication":n.roots.len()>1,"contrarySourcePremiseEvidence":contrary,"sourceTruthIndependentlyEstablished":false,"worldFactsAsserted":false,"causalIdentificationEstablished":false}));
 }
 for (ri,r) in rules.iter().enumerate(){if !current_keys.contains(&receipt_key(&r.receipt))||nodes.iter().any(|n|n.rule==Some(ri)){continue;}let missing=r.premises.iter().filter(|p|!nodes.iter().any(|n|{let mut b=Bindings::new();semantic::unify_atom(p,&n.atom,&mut b).unwrap_or(false)})).collect::<Vec<_>>();unresolved.push(json!({"originalRuleReceipt":original_pin(&r.receipt),"unestablishedPremises":missing,"jointBindingUnestablished":missing.is_empty(),"absenceIsFalse":false}));}
 let temporal=temporal_paths(&nodes,&current_keys,c)?;let (conditional,conditional_bounded)=conditional_chains(&rules,&nodes,&current_keys,c)?;Ok(json!({"schema":"asterion.control.exact-source-prerequisite-composition/1","revalidatedOriginalClauseReceipts":persisted,"implications":implications,"actualStrictTemporalSourceChains":temporal,"actualUnobservedSourceConditionalChains":conditional,"actualAttributedOperatorScopes":attributed,"conditionalChainBoundedSearchIncomplete":conditional_bounded,"unresolvedOriginalRulePremises":unresolved,"actualJoinAttempts":attempts,"boundedSearchIncomplete":bounded,"sourcePermissionsRevalidated":true,"currentOwnerRevisionsNotOverwritten":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))
}
