//! Bounded forward composition of exact source-grounded premises and rules.
//! The proof DAG is separate from world knowledge. Current direct user claims
//! can establish or oppose a prerequisite, but never silently overwrite an
//! attributed document claim. Neither causal identification nor chronology
//! follows from the order of ordinary conversational turns.
use super::*;
// Source proof scale is derived from the actual interaction memory grant. A
// search that runs out of its allocation publishes an explicit incomplete
// result; no missing premise is treated as false due to search exhaustion.
struct ProofGrant { bytes:usize, work:usize, nodes:usize, output_bytes:usize }
impl ProofGrant {
 fn from_interaction(s:&Interaction,work_grant:u64)->Self{
  let available=usize::try_from(s.meaning_memory_grant).unwrap_or(usize::MAX);
  let bytes=if available==0{192<<10}else{available/8};
  let work=(bytes/64).min(usize::try_from(work_grant).unwrap_or(usize::MAX));
  Self{bytes,work,nodes:(bytes/1024).min(work),output_bytes:bytes/3}
 }
}
type Shape=(String,usize,bool);
fn shape(a:&Atom)->Shape{(a.predicate.clone(),a.arguments.len(),a.negative)}

const FIELD:&str="sourceDocumentConditionalDiscourse";
#[derive(Clone)]
struct Node{atom:Atom,roots:BTreeSet<String>,parents:Vec<usize>,rule:Option<usize>,leaf:std::sync::Arc<Value>,depth:usize}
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
fn temporal_paths(nodes:&[Node],current:&BTreeSet<String>,grant:&ProofGrant,c:&AtomicBool)->Result<(Vec<Value>,bool),String>{
 let edges=nodes.iter().enumerate().filter(|(_,n)|n.rule.is_none()&&!n.atom.negative&&n.atom.predicate=="event_before"&&n.atom.arguments.len()==2&&n.atom.arguments.iter().all(|v|v.as_str().is_some_and(|id|id.starts_with("event:")))).map(|(i,_)|i).collect::<Vec<_>>();
 let mut outgoing=BTreeMap::<String,Vec<usize>>::new();for &i in &edges{outgoing.entry(nodes[i].atom.arguments[0].to_string()).or_default().push(i);}
 let mut paths=Vec::<Vec<usize>>::new();let mut bounded=edges.len()>grant.nodes;for i in edges.iter().take(grant.nodes){paths.push(vec![*i]);}
 let mut cursor=0;let mut result=vec![];let mut seen=BTreeSet::new();let mut work=grant.work;let mut result_bytes=0usize;
 while cursor<paths.len(){if work==0||result_bytes>=grant.output_bytes{bounded=true;break;}work-=1;stop(c)?;let path=paths[cursor].clone();cursor+=1;let first=&nodes[path[0]].atom;let last=&nodes[*path.last().unwrap()].atom;
  if path.len()>1&&first.arguments[0]!=last.arguments[1]&&path.iter().any(|i|current.contains(&receipt_key(&nodes[*i].leaf))){
   let key=json!([first.arguments[0],last.arguments[1],path]).to_string();if seen.insert(key){
    let contrary=path.iter().any(|i|nodes.iter().any(|r|r.atom==nodes[*i].atom.opposite()||r.atom.predicate=="event_before"&&!r.atom.negative&&r.atom.arguments==vec![nodes[*i].atom.arguments[1].clone(),nodes[*i].atom.arguments[0].clone()]))||nodes.iter().any(|r|r.atom.predicate=="event_before"&&!r.atom.negative&&r.atom.arguments==vec![last.arguments[1].clone(),first.arguments[0].clone()]);
    let roots=path.iter().flat_map(|i|nodes[*i].roots.iter().cloned()).collect::<BTreeSet<_>>();
    let row=json!({"earlierSourceScopedEvent":first.arguments[0],"laterSourceScopedEvent":last.arguments[1],"strictTemporalSourceSteps":path.iter().map(|i|json!({"atom":nodes[*i].atom,"originalSourceReceipt":original_pin(&nodes[*i].leaf)})).collect::<Vec<_>>(),"sourceRoots":roots,"exactEventIdentityRequired":true,"contraryOrderingEvidence":contrary,"causalIdentificationEstablished":false,"actualOccurrenceEstablished":false});result_bytes=result_bytes.saturating_add(row.to_string().len());if result_bytes>grant.output_bytes{bounded=true;break;}result.push(row);
   }
  }
  for i in outgoing.get(&last.arguments[1].to_string()).into_iter().flatten(){if work==0{bounded=true;break;}work-=1;if path.contains(i)||nodes[*i].atom.arguments[0]!=last.arguments[1]||path.iter().any(|j|nodes[*j].atom.arguments[0]==nodes[*i].atom.arguments[1]){continue;}let mut p=path.clone();p.push(*i);if paths.len()>=grant.nodes{bounded=true;break;}paths.push(p);}
 }
 Ok((result,bounded))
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
 !premises.is_empty()&&vars(std::slice::from_ref(conclusion)).is_subset(&vars(premises))
}
fn conditional_chains(rules:&[RuleRow],nodes:&[Node],current:&BTreeSet<String>,grant:&ProofGrant,c:&AtomicBool)->Result<(Vec<Value>,bool),String>{
 let mut frontier=vec![];let mut result=vec![];let mut seen=BTreeSet::new();let mut bounded=false;let mut work=0usize;
 let mut dependent=BTreeMap::<Shape,BTreeSet<usize>>::new();let mut providers=BTreeMap::<Shape,BTreeSet<usize>>::new();
 for(i,r)in rules.iter().enumerate(){for p in &r.premises{dependent.entry(shape(p)).or_default().insert(i);}providers.entry(shape(&r.conclusion)).or_default().insert(i);}
 // A source-rule state represents the whole AND set of conditions, not
 // one preferred linear chain. Its actual source rule lineage remains
 // part of identity, so independent alternatives are not collapsed.
 let state_key=|premises:&[Atom],conclusion:&Atom,steps:&[usize]|->Result<String,String>{
  let mut atoms=vec![conclusion.clone()];atoms.extend_from_slice(premises);
  let map=vars(&atoms).into_iter().enumerate().map(|(i,name)|(name,json!({"var":format!("source_compose_canonical_{i}")}))).collect::<Bindings>();
  let head=semantic::substitute_atom(conclusion,&map)?;
  let mut body=premises.iter().map(|p|semantic::substitute_atom(p,&map)).collect::<Result<Vec<_>,_>>()?;body.sort_by_key(Atom::key);body.dedup();
  let rules=steps.iter().copied().collect::<BTreeSet<_>>();
  Ok(json!([body,head,rules]).to_string())
 };
 for (i,r) in rules.iter().enumerate(){
  if !range_restricted(&r.premises,&r.conclusion){continue;}
  if frontier.len()>=grant.nodes{bounded=true;break;}
  let (premises,conclusion)=renamed(r,0)?;
  let steps=vec![i];let key=state_key(&premises,&conclusion,&steps)?;
  if seen.insert(key){frontier.push(ConditionalChain{premises,conclusion,steps,witnesses:vec![]});}
 }
 let mut cursor=0;let mut result_bytes=0usize;
 'search:while cursor<frontier.len(){
  stop(c)?;let chain=frontier[cursor].clone();cursor+=1;
  // Enumerate source-backed alternatives lazily. Neither a large rule
  // inventory nor a high-arity original objective allocates its full product
  // before the physical search grant is applied.
  let output_shape=shape(&chain.conclusion);
  let forward=dependent.get(&output_shape).into_iter().flatten().flat_map(|&ri|{
   let expected=output_shape.clone();
   rules[ri].premises.iter().enumerate().filter_map(move |(pi,p)|(shape(p)==expected).then_some((ri,pi,false)))
  });
  let backward=chain.premises.iter().enumerate().flat_map(|(pi,p)|providers.get(&shape(p)).into_iter().flatten().map(move |&ri|(ri,pi,true)));
  for(ri,pi,backward)in forward.chain(backward){
   if work>=grant.work||frontier.len()>=grant.nodes||result_bytes>=grant.output_bytes{bounded=true;break 'search;}
   work+=1;let rule=&rules[ri];if !range_restricted(&rule.premises,&rule.conclusion){continue;}
   let (next_pre,next_conclusion)=renamed(rule,chain.steps.len())?;
   let (upstream,downstream)=if backward{(&next_conclusion,&chain.premises[pi])}else{(&chain.conclusion,&next_pre[pi])};
   let mut binding=Bindings::new();if !semantic::unify_atom(upstream,downstream,&mut binding)?{continue;}
   let (mut premises,conclusion)=if backward{
    let p=chain.premises.iter().enumerate().filter(|(i,_)|*i!=pi).map(|(_,a)|a).chain(next_pre.iter()).map(|a|semantic::substitute_atom(a,&binding)).collect::<Result<Vec<_>,_>>()?;
    (p,semantic::substitute_atom(&chain.conclusion,&binding)?)
   }else{
    let p=chain.premises.iter().chain(next_pre.iter().enumerate().filter(|(i,_)|*i!=pi).map(|(_,a)|a)).map(|a|semantic::substitute_atom(a,&binding)).collect::<Result<Vec<_>,_>>()?;
    (p,semantic::substitute_atom(&next_conclusion,&binding)?)
   };
   premises.sort_by_key(Atom::key);premises.dedup();
   if !range_restricted(&premises,&conclusion)||premises.contains(&conclusion)||premises.iter().any(|a|premises.contains(&a.opposite())){continue;}
   let mut steps=chain.steps.clone();steps.push(ri);
   let key=state_key(&premises,&conclusion,&steps)?;
   if !seen.insert(key){continue;}
   let mut witnesses=chain.witnesses.clone();
   witnesses.push(json!({"consumedIntermediateSourceConclusion":semantic::substitute_atom(upstream,&binding)?,"matchedNextPremise":semantic::substitute_atom(downstream,&binding)?,"previouslyComposedSourceRuleIndexes":chain.steps,"newOriginalSourceRuleIndex":ri,"matchedOriginalPremiseIndex":pi,"actualBackwardSidePremiseExpansion":backward,"actualOriginalAccumulatedPremiseCount":chain.premises.len(),"actualJointUnifier":binding}));
   if steps.iter().any(|i|current.contains(&receipt_key(&rules[*i].receipt))){
    let ground=premises.iter().chain(std::iter::once(&conclusion)).all(|a|a.validate(true).is_ok());
    let contrary=if ground{premises.iter().chain(std::iter::once(&conclusion)).any(|a|nodes.iter().any(|n|n.atom==a.opposite()))}else{false};
    let roots=steps.iter().filter_map(|i|rules[*i].receipt["actualOriginalSourceRoot"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
    let row=json!({"conditionalPremises":premises,"conditionalConclusion":conclusion,"actualSourceRuleSequence":steps.iter().map(|i|original_pin(&rules[*i].receipt)).collect::<Vec<_>>(),"actualIntermediateUnificationWitnesses":witnesses,"sourceRoots":roots,"actualChainDepth":steps.len(),"allRemainingSidePremisesRetained":true,"actualJoinedMultiplePrerequisiteBranches":witnesses.iter().any(|w|w["actualBackwardSidePremiseExpansion"]==true&&w["actualOriginalAccumulatedPremiseCount"].as_u64().unwrap_or(0)>1)&&witnesses.len()>1,"rangeRestricted":true,"groundExpression":ground,"exactGroundContraryEvidence":contrary,"premiseObservationNotEstablishedByRuleComposition":true,"worldFactsAsserted":false,"necessityOrCausalIdentificationEstablished":false});
    result_bytes=result_bytes.saturating_add(row.to_string().len());if result_bytes>grant.output_bytes{bounded=true;break 'search;}result.push(row);
   }
   frontier.push(ConditionalChain{premises,conclusion,steps,witnesses});
  }
 }
 result.sort_by_key(|r|(std::cmp::Reverse(r["actualChainDepth"].as_u64().unwrap_or(0)),r["conditionalConclusion"].to_string()));Ok((result,bounded))
}

#[path="document_attributed_scope.rs"]mod attributed_scope;
pub(super) fn acquire_attributed_scope(raw:&str,root:&str,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{attributed_scope::acquire(raw,root,memory,c)}
pub(super) fn circumstance_assessment(s:&Interaction,composition:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{attributed_scope::circumstance_assessment(s,composition,grant,c)}
pub(super) fn realize_source_conditionals(s:&Interaction,composition:&Value,grant:&Value,c:&AtomicBool)->Result<Vec<String>,String>{
 let computed;let assessment=if composition["actualCurrentQuestionCircumstanceAssessment"].is_object(){&composition["actualCurrentQuestionCircumstanceAssessment"]}else{computed=circumstance_assessment(s,composition,grant,c)?;&computed};let mut output=attributed_scope::realize_circumstance(assessment);if output.is_empty(){output.extend(attributed_scope::realize(composition,&s.language));}let mut seen=BTreeSet::new();let lang=s.language.as_str();
 // Prefer exact current question targets over unrelated long derivations.
 // A source proof can be large; realization reuses identical native atoms
 // and charges the actual response grant instead of discarding all chains
 // after a fixed premise or conclusion count.
 let requested=s.meaning["atoms"].as_array().into_iter().flatten().filter_map(|a|decode::<Atom>(a,"current source question").ok()).collect::<Vec<_>>();
 let mut ranked=composition["actualUnobservedSourceConditionalChains"].as_array().into_iter().flatten().filter(|r|r["groundExpression"]==true&&r["exactGroundContraryEvidence"]!=true).collect::<Vec<_>>();
 ranked.sort_by_key(|r|{let matched=decode::<Atom>(&r["conditionalConclusion"],"source conclusion").is_ok_and(|a|requested.iter().any(|q|semantic::unify_atom(q,&a,&mut Bindings::new()).unwrap_or(false)));(!matched,r["conditionalPremises"].as_array().map_or(usize::MAX,Vec::len),std::cmp::Reverse(r["actualChainDepth"].as_u64().unwrap_or(0)))});
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=grant["work"].as_u64().unwrap_or(4096)/32;let response_bytes=memory/2048;let mut used=output.iter().map(|x|x.len()as u64).sum::<u64>();let mut memo=BTreeMap::<String,Option<String>>::new();
 let mut realize=|atom:&Value,work:&mut u64|->Result<Option<String>,String>{let key=atom.to_string();if let Some(v)=memo.get(&key){return Ok(v.clone());}if *work==0{return Ok(None);}*work-=1;let v=dialogue::realize_document_conclusion(s,atom,grant,c)?.map(|t|t.trim().trim_end_matches(['.','。']).to_owned());memo.insert(key,v.clone());Ok(v)};
 for chain in ranked{
  stop(c)?;if work==0||used>=response_bytes{break;}work-=1;let Some(pre)=chain["conditionalPremises"].as_array()else{continue;};if pre.is_empty(){continue;}
  let key=json!([pre,chain["conditionalConclusion"]]).to_string();if !seen.insert(key){continue;}
  let mut parts=vec![];for atom in pre{let Some(text)=realize(atom,&mut work)?else{break;};parts.push(text);}
  if parts.len()!=pre.len(){continue;}let Some(end)=realize(&chain["conditionalConclusion"],&mut work)?else{continue;};
  let conjunction=match lang{"fr"=>" et ","de"=>" und ","ja"=>"、かつ ",_=>" and "};let antecedent=parts.join(conjunction);
  let sentence=match lang{"fr"=>format!("En combinant les règles des sources : si {antecedent}, alors {end} (conditions non vérifiées ici)."),"de"=>format!("Aus den Quellenregeln folgt: Wenn {antecedent}, dann {end} (Voraussetzungen hier nicht überprüft)."),"ja"=>format!("資料の規則を組み合わせると、{antecedent}なら、{end}となります（前提は未確認です）。"),_=>format!("Combining the source rules: if {antecedent}, then {end}. The prerequisites have not been independently verified here.")};
  if used.saturating_add(sentence.len()as u64)>response_bytes{break;}used+=sentence.len()as u64;output.push(sentence);
 }
 Ok(output)
}
pub(super) fn compose(s:&Interaction,receipts:&BTreeMap<String,Value>,work_grant:u64,c:&AtomicBool)->Result<Value,String>{
 let docs=s.evidence.explanatory_prose_documents()?;let mut selected=BTreeMap::new();let grant=ProofGrant::from_interaction(s,work_grant);let mut bounded=false;
 for receipt in receipts.values(){if receipt_valid(receipt,&docs){selected.insert(receipt_key(receipt),receipt.clone());}}
 let current_keys=selected.keys().cloned().collect::<BTreeSet<_>>();let previous=&s.discourse[FIELD];
 // Prior language interpretations are reusable only with identical native
 // source model revision and exact currently authorized source content.
 if previous["schema"]=="asterion.control.source-document-conditional-discourse/1"&&previous["languageModelRevision"]==s.model["revision"]{
  for receipt in previous["receipts"].as_array().into_iter().flatten(){if receipt_valid(receipt,&docs){selected.entry(receipt_key(receipt)).or_insert_with(||receipt.clone());}}
 }
 let mut nodes=Vec::<Node>::new();let mut rules=Vec::<RuleRow>::new();let mut persisted=vec![];let mut attributed=vec![];let mut partial_scopes=vec![];let mut receipt_bytes=0usize;
 let mut selected=selected.into_values().collect::<Vec<_>>();selected.sort_by_key(|r|!current_keys.contains(&receipt_key(r)));
 for receipt in selected{stop(c)?;let cost=serde_json::to_vec(&receipt).map_err(|e|e.to_string())?.len();if receipt_bytes.saturating_add(cost)>grant.bytes{bounded=true;continue;}receipt_bytes+=cost;persisted.push(receipt.clone());let Some(root)=receipt["actualOriginalSourceRoot"].as_str()else{continue;};let m=&receipt["actualIndependentNativeSemanticReading"]["meaning"];if m["act"]=="source-attributed-operator-scope"{attributed.push(json!({"originalSourceReceipt":original_pin(&receipt),"exactSourceOperatorScope":m}));continue;}
  if m["act"]=="assert"{let leaf=std::sync::Arc::new(receipt.clone());for atom in m["atoms"].as_array().into_iter().flatten().filter_map(|v|decode::<Atom>(v,"original source assertion").ok()).filter(|a|a.validate(true).is_ok()){if atom.predicate=="source_attributed_scoped_clause"{partial_scopes.push(json!({"originalSourceReceipt":original_pin(&receipt),"exactSourcePartialRoleScope":atom,"ordinaryLogicalPropositionNotEstablished":true}));continue;}if nodes.len()>=grant.nodes/2{bounded=true;break;}nodes.push(Node{atom,roots:BTreeSet::from([root.into()]),parents:vec![],rule:None,leaf:leaf.clone(),depth:0});}}
  if m["act"]=="rule"{if let(Ok(premises),Ok(conclusion))=(decode::<Vec<Atom>>(&m["premises"],"original conditional premises"),decode::<Atom>(&m["conclusion"],"original conditional conclusion")){if !premises.is_empty()&&premises.iter().all(|a|a.validate(false).is_ok())&&conclusion.validate(false).is_ok(){if rules.len()<grant.nodes/2{rules.push(RuleRow{premises,conclusion,receipt});}else{bounded=true;}}}}
 }
 // Owner evidence is projected only by exact rule/statement signature.
 // Current native store supplies the surviving source roots after revisions.
 let keys=rules.iter().flat_map(|r|r.premises.iter().chain(std::iter::once(&r.conclusion))).chain(nodes.iter().map(|n|&n.atom)).map(|a|(a.predicate.clone(),a.arguments.len())).collect::<BTreeSet<_>>();
 let mut owner_seen=BTreeSet::new();
 for f in s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)&&!f.sources.is_empty()&&f.sources.iter().all(|id|registered_utterance(id))&&keys.contains(&(f.atom.predicate.clone(),f.atom.arguments.len()))){
  if nodes.len()>=grant.nodes/2{bounded=true;break;}if f.atom.validate(true).is_err(){continue;}if !owner_seen.insert(json!([f.atom,f.sources]).to_string()){continue;}
  nodes.push(Node{atom:f.atom.clone(),roots:f.sources.iter().cloned().collect(),parents:vec![],rule:None,leaf:std::sync::Arc::new(owner_leaf(s,&f.atom,&f.sources,&f.id)),depth:0});
 }
 let mut seen=BTreeSet::new();let mut attempts=0usize;let mut derived=vec![];
 let mut index=BTreeMap::<Shape,Vec<usize>>::new();
 for(i,n)in nodes.iter().enumerate(){index.entry(shape(&n.atom)).or_default().push(i);}
 // Reconsider a rule only when some participating relation actually grew.
 // Indexing and ordering the joins by relation cardinality preserves the
 // same exact unification semantics while avoiding irrelevant scans.
 let mut last_sizes=BTreeMap::<usize,Vec<usize>>::new();
 loop {
  let before=nodes.len();
  'rules:for (ri,r) in rules.iter().enumerate(){stop(c)?;
   let sizes=r.premises.iter().map(|p|index.get(&shape(p)).map_or(0,Vec::len)).collect::<Vec<_>>();
   let prior=last_sizes.get(&ri).cloned().unwrap_or_else(||vec![0;sizes.len()]);
   if sizes.contains(&0)||prior==sizes{continue;}
   last_sizes.insert(ri,sizes.clone());
   // Semi-naive native source reasoning: the earliest premise that uses
   // genuinely new evidence owns a binding. Old Cartesian combinations
   // are never repeated merely because one unrelated role acquired a fact.
   // Snapshot cardinalities isolate this quantum from nodes derived below.
   let mut order=(0..r.premises.len()).collect::<Vec<_>>();order.sort_by_key(|i|sizes[*i]);
   for (pivot_pos,&pivot) in order.iter().enumerate(){
    if prior[pivot]>=sizes[pivot]{continue;}
    let mut joins=vec![(Bindings::new(),Vec::<usize>::new())];
    for (position,&pi) in order.iter().enumerate(){
     let premise=&r.premises[pi];let mut next=Vec::new();
     let Some(candidates)=index.get(&shape(premise))else{joins=vec![];break;};
     let start=if position==pivot_pos{prior[pi]}else{0};
     let end=if position<pivot_pos{prior[pi]}else{sizes[pi]};
     if start>=end{joins=vec![];break;}
     let Some(delta)=candidates.get(start..end)else{return Err("E_INTEGRITY: original document dependency frontier changed".into());};
     for(binding,parents)in joins{for &i in delta{
      if attempts>=grant.work||next.len()>=grant.nodes{bounded=true;break 'rules;}attempts+=1;
      let mut b=binding.clone();if semantic::unify_atom(premise,&nodes[i].atom,&mut b)?{let mut p=parents.clone();p.push(i);next.push((b,p));}
     }}
     joins=next;if joins.is_empty(){break;}
    }
    for(binding,mut parents)in joins{if nodes.len()>=grant.nodes{bounded=true;break 'rules;}
     let atom=semantic::substitute_atom(&r.conclusion,&binding)?;if atom.validate(true).is_err()||has_ancestor(&nodes,&parents,&atom){continue;}
     let depth=parents.iter().map(|i|nodes[*i].depth).max().unwrap_or(0)+1;
     let mut roots=parents.iter().flat_map(|i|nodes[*i].roots.iter().cloned()).collect::<BTreeSet<_>>();
     if let Some(root)=r.receipt["actualOriginalSourceRoot"].as_str(){roots.insert(root.into());}
     parents.sort_unstable();parents.dedup();let key=json!([atom,ri,parents]).to_string();if !seen.insert(key){continue;}
     let i=nodes.len();index.entry(shape(&atom)).or_default().push(i);nodes.push(Node{atom,roots,parents,rule:Some(ri),leaf:std::sync::Arc::new(Value::Null),depth});derived.push((i,binding));
    }
   }
  }
  if before==nodes.len()||attempts>=grant.work||nodes.len()>=grant.nodes{break;}
 }
 let mut implications=vec![];let mut unresolved=vec![];let mut unresolved_bytes=0usize;
 // Conflict is tested after all derivations, including opposite conclusions
 // and every transitive premise, so late alternatives invalidate no evidence.
 let opposites=nodes.iter().map(|n|n.atom.key()).collect::<BTreeSet<_>>();
 let requested=s.meaning["atoms"].as_array().into_iter().flatten().filter_map(|a|decode::<Atom>(a,"current source question").ok()).collect::<Vec<_>>();
 let relevance=|a:&Atom|requested.iter().any(|q|semantic::unify_atom(q,a,&mut Bindings::new()).unwrap_or(false)||semantic::unify_atom(&q.opposite(),a,&mut Bindings::new()).unwrap_or(false));
 derived.sort_by_key(|(i,_)|(!relevance(&nodes[*i].atom),std::cmp::Reverse(nodes[*i].depth),*i));
 let mut implication_bytes=0usize;for(i,binding) in derived{let n=&nodes[i];let indices=proof_nodes(&nodes,i);let contrary=indices.iter().any(|j|opposites.contains(&nodes[*j].atom.opposite().key()));
  if !indices.iter().any(|j|{let v=&nodes[*j];current_keys.contains(&receipt_key(&v.leaf))||v.rule.is_some_and(|r|current_keys.contains(&receipt_key(&rules[r].receipt)))}){continue;}
  let proof=indices.iter().map(|j|{let v=&nodes[*j];json!({"node":j,"atom":v.atom,"parents":v.parents,"originalSourceRuleReceipt":v.rule.map(|r|original_pin(&rules[r].receipt)),"exactSourceOrCurrentOwnerReceipt":if v.leaf["actualOriginalSourceRoot"].is_string(){original_pin(&v.leaf)}else{v.leaf.as_ref().clone()},"sourceRoots":v.roots,"contraryEvidencePresent":opposites.contains(&v.atom.opposite().key())})}).collect::<Vec<_>>();
  let r=&rules[n.rule.unwrap()];
  let row=json!({"conditionalConclusion":n.atom,"actualGroundedSourcePremises":n.parents.iter().map(|p|json!({"atom":nodes[*p].atom,"proofNode":p})).collect::<Vec<_>>(),"originalSourceRuleReceipt":original_pin(&r.receipt),"actualJointSourceBinding":binding,"actualSourcePrerequisiteProofGraph":proof,"actualChainDepth":n.depth,"sourceRoots":n.roots,"crossSourceConditionalImplication":n.roots.len()>1,"contrarySourcePremiseEvidence":contrary,"sourceTruthIndependentlyEstablished":false,"worldFactsAsserted":false,"causalIdentificationEstablished":false});implication_bytes=implication_bytes.saturating_add(row.to_string().len());if implication_bytes>grant.output_bytes{bounded=true;break;}implications.push(row);
 }
 for (ri,r) in rules.iter().enumerate(){if !current_keys.contains(&receipt_key(&r.receipt))||nodes.iter().any(|n|n.rule==Some(ri)){continue;}let missing=r.premises.iter().filter(|p|!nodes.iter().any(|n|{let mut b=Bindings::new();semantic::unify_atom(p,&n.atom,&mut b).unwrap_or(false)})).collect::<Vec<_>>();let row=json!({"originalRuleReceipt":original_pin(&r.receipt),"unestablishedPremises":missing,"jointBindingUnestablished":missing.is_empty(),"absenceIsFalse":false});unresolved_bytes=unresolved_bytes.saturating_add(row.to_string().len());if unresolved_bytes>grant.output_bytes{bounded=true;break;}unresolved.push(row);}
 let (temporal,temporal_bounded)=temporal_paths(&nodes,&current_keys,&grant,c)?;let (conditional,conditional_bounded)=conditional_chains(&rules,&nodes,&current_keys,&grant,c)?;Ok(json!({"schema":"asterion.control.exact-source-prerequisite-composition/1","revalidatedOriginalClauseReceipts":persisted,"implications":implications,"actualStrictTemporalSourceChains":temporal,"actualUnobservedSourceConditionalChains":conditional,"actualAttributedOperatorScopes":attributed,"actualAttributedPartialClauseScopes":partial_scopes,"conditionalChainBoundedSearchIncomplete":conditional_bounded,"unresolvedOriginalRulePremises":unresolved,"actualJoinAttempts":attempts,"boundedSearchIncomplete":bounded||temporal_bounded||conditional_bounded,"actualSourceProofResourceGrantBytes":grant.bytes,"actualSourceProofResourceGrantOperations":grant.work,"sourcePermissionsRevalidated":true,"currentOwnerRevisionsNotOverwritten":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))
}
