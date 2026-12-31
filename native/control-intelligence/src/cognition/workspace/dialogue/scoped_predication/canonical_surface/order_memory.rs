//! Reusable anonymous constituent order learned from an actually replayed
//! native response. It contains no answer text, predicate spelling, lexical
//! term, entity or private value. Exact original source bytes, project scope,
//! source dependencies and grammar revision qualify later reuse only as a
//! search proposal; the later complete meaning is independently replayed.
use super::*;
#[path="order_memory/productive_order.rs"] mod productive_order;
pub(super) fn anonymous_role(raw:&str)->String{productive_order::anonymous_role(raw)}
pub(super) fn productive_topology(p:&Program)->Value{productive_order::topology(p)}
const FIELD:&str="nativeCanonicalSurfaceOrderSolutions";
const SCHEMA:&str="asterion.control.source-scoped-anonymous-order/1";
fn tree_shape(v:&Value)->Value{json!({"relation":v["relation"].as_str().unwrap_or("").split(':').next().unwrap_or(""),"pos":v["partOfSpeech"],"features":v["sourceGrammaticalFeatures"],"children":v["children"].as_array().into_iter().flatten().map(tree_shape).collect::<Vec<_>>()})}
fn role_shape(row:&Value)->Value{
 let role=row["role"].as_str().unwrap_or("");let (kind,cases)=if let Some((kind,encoded))=role.split_once(':'){let count=serde_json::from_str::<Vec<Value>>(encoded).ok().map_or(0,|v|v.len());(kind,count)}else{(role,0)};
 let operand=&row["operand"];json!({"kind":kind,"caseMarkerCount":cases,"operandMode":operand["mode"],"grammaticalNumber":operand["grammaticalNumber"],"nominalHeadPos":operand["actualNominalHeadPartOfSpeech"],"hasNominalHead":!operand["head"].is_null(),"nominalQualifierStructures":operand["constraints"].as_array().into_iter().flatten().map(tree_shape).collect::<Vec<_>>(),"variableRole":!semantic::variables(&operand["term"]).is_empty()})
}
pub(super) fn shape(p:&Program)->Value{
 let frame=&p.target.atom.arguments[1];let scope=&frame["scope"];
 let mut result=json!({"language":p.language,"grammarRevision":p.grammar_revision,"sourceInventoryRevision":p.source_inventory_revision,"queryScope":p.query,"negative":p.atom.negative,
 "roles":frame["roles"].as_array().into_iter().flatten().map(role_shape).collect::<Vec<_>>(),
 "tenseAlternatives":scope["tenseAlternatives"],"aspectAlternatives":scope["aspectAlternatives"],
 "auxiliaryStructures":scope["auxiliaryOperators"].as_array().into_iter().flatten().map(|r|json!({"aspect":r["actualMorphologicalAspect"],"mood":r["actualMood"]})).collect::<Vec<_>>(),
 "modifierStructures":scope["mandatorySourceModifiers"].as_array().into_iter().flatten().map(tree_shape).collect::<Vec<_>>(),
 "embeddedStructures":scope["mandatoryEmbeddedClauseScopes"].as_array().into_iter().flatten().map(|r|json!({"role":r["role"],"tree":tree_shape(&r["actualEmbeddedSourceScope"])})).collect::<Vec<_>>(),
 "particleCount":scope["particleOperators"].as_array().map(Vec::len).unwrap_or(0),
 "leafRoleKinds":p.leaves.iter().map(|l|l.kind.split(':').next().unwrap_or("")).collect::<Vec<_>>(),
 "constituentTopology":p.groups.iter().map(|g|json!({"kind":g.kind,"parts":g.parts,"permutable":g.permutable})).collect::<Vec<_>>()});if !scope["actualFiniteRootMood"].is_null(){result["actualFiniteRootMood"]=scope["actualFiniteRootMood"].clone();}result
}
pub(super) fn shape_pin(shape:&Value)->Result<String,String>{digest("control.canonical-surface-anonymous-structural-shape",shape)}
fn pin(v:&Value)->Result<String,String>{let mut body=v.clone();body.as_object_mut().map(|m|m.remove("digest"));digest("control.source-scoped-anonymous-native-surface-order",&body)}
fn valid(v:&Value)->bool{v["schema"]==SCHEMA&&v["originalSource"].as_str().is_some_and(registered_utterance)&&v["shapeDigest"].as_str()==shape_pin(&v["anonymousStructuralShape"]).ok().as_deref()&&v["digest"].as_str()==pin(v).ok().as_deref()&&v["actualNoOriginalReplyTextOrConceptValuesRetained"]==true}
struct Availability{entries:Vec<Value>,retained:BTreeSet<String>,admitted:BTreeSet<String>,live_roots:BTreeSet<String>}
impl Availability{fn new(s:&Interaction)->Self{let entries=super::super::super::conversation_graph::entries(s);let retained=entries.iter().filter_map(|r|r["originalSource"].as_str().map(str::to_owned)).collect();let admitted=s.evidence.roots().map(str::to_owned).collect();let live_roots=s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()).flat_map(|f|f.sources.iter().cloned()).collect();Self{entries,retained,admitted,live_roots}}}
fn origin(s:&Interaction,row:&Value,availability:&Availability)->bool{
 let Some(source)=row["originalSource"].as_str()else{return false;};let Some(a)=row["originalSourceOffset"].as_u64()else{return false;};let Some(len)=row["originalSourceByteLength"].as_u64()else{return false;};let Some(b)=a.checked_add(len)else{return false;};
 let matches=|text:&str,offset:u64|a.checked_sub(offset).zip(b.checked_sub(offset)).and_then(|(a,b)|text.get(a as usize..b as usize)).is_some_and(|text|row["originalSourceTextSha256"]==asterion_store::persistence::hash(text.as_bytes()));
 if source==s.source&&matches(&s.text,s.source_text_origin_offset){return true;}
 availability.entries.iter().any(|entry|entry["originalSource"]==source&&entry["originalText"].as_str().zip(entry["originalUtteranceByteSpan"][0].as_u64()).is_some_and(|(text,offset)|matches(text,offset)))
}
fn authorized(s:&Interaction,row:&Value,availability:&Availability)->bool{
 if !valid(row)||row["projectIdentity"]!=json!(super::super::super::super::meaning_context::project_identity(s))||!origin(s,row,availability){return false;}
 row["sourceRoots"].as_array().is_some_and(|roots|roots.iter().all(|v|if let Some(root)=v.as_str(){if root==s.source||Some(root)==row["originalSource"].as_str(){true}else if registered_utterance(root){availability.retained.contains(root)||availability.live_roots.contains(root)}else{availability.admitted.contains(root)}}else{false}))
}
fn rows(s:&Interaction)->Vec<&Value>{let field=&s.discourse[FIELD];let mut rows=if field.is_array(){field.as_array().into_iter().flatten().collect::<Vec<_>>()}else{field["byShape"].as_object().into_iter().flat_map(|m|m.values()).flat_map(|v|v.as_array().into_iter().flatten()).collect::<Vec<_>>()};rows.retain(|v|valid(v));rows}
fn indexed_rows<'a>(s:&'a Interaction,identity:&str)->Vec<&'a Value>{let field=&s.discourse[FIELD];if let Some(rows)=field["byShape"][identity].as_array(){rows.iter().collect()}else{field.as_array().into_iter().flatten().filter(|v|v["shapeDigest"]==identity).collect()}}
fn index(rows:Vec<Value>,ordinal:u64)->Value{
 let mut map=BTreeMap::<String,Vec<Value>>::new();let mut contexts=BTreeMap::<String,BTreeSet<String>>::new();
 for row in rows{if let Some(id)=row["shapeDigest"].as_str(){if let Ok(context)=productive_order::context_key(&row["anonymousStructuralShape"]){contexts.entry(context).or_default().insert(id.to_owned());}map.entry(id.to_owned()).or_default().push(row);}}
 json!({"schema":SCHEMA,"nextObservationOrdinal":ordinal,"byShape":map,"byProductiveGrammarContext":contexts,"actualAnonymousGrammarOrderIndex":true})
}
fn transfer_rows<'a>(s:&'a Interaction,structural:&Value)->Result<Vec<&'a Value>,String>{
 let field=&s.discourse[FIELD];let context=productive_order::context_key(structural)?;
 if let Some(keys)=field["byProductiveGrammarContext"][&context].as_array(){return Ok(keys.iter().filter_map(Value::as_str).flat_map(|key|field["byShape"][key].as_array().into_iter().flatten()).collect());}
 if field["byProductiveGrammarContext"].is_object(){return Ok(vec![]);}
 // Older exact shape banks have no coarse grammatical context index. Use
 // their immutable anonymous source receipts; future retention indexes them.
 Ok(if field.is_array(){field.as_array().into_iter().flatten().collect()}else{field["byShape"].as_object().into_iter().flat_map(|m|m.values()).flat_map(|v|v.as_array().into_iter().flatten()).collect()})
}
pub(super) fn proposals(s:&Interaction,p:&Program,memory:u64,budget:u64,c:&AtomicBool)->Result<(Vec<(State,Value)>,u64),String>{
 if budget==0||c.load(Ordering::Acquire)||s.discourse[FIELD].is_null(){return Ok((vec![],0));}
 let structural=shape(p);let identity=shape_pin(&structural)?;let mut result=vec![];let mut seen=BTreeSet::new();let preferred=p.groups.iter().map(|g|(0..g.parts.len()).collect::<Vec<_>>()).collect::<Vec<_>>();let mut used=0u64;let mut remaining=budget;let candidates=indexed_rows(s,&identity);let availability=Availability::new(s);
 for row in candidates{if remaining==0||c.load(Ordering::Acquire){break;}remaining-=1;if row["shapeDigest"]!=identity||row["anonymousStructuralShape"]!=structural||!authorized(s,row,&availability){continue;}let Ok(order)=decode::<Vec<Vec<usize>>>(&row["actualPreviouslyVerifiedConstituentOrder"],"anonymous source grammatical order")else{continue;};if order==preferred||!seen.insert(order.clone()){continue;}
  let state=State{lexical:vec![0;p.leaves.len()],orders:order,first_axis:0};if !valid_state(p,&state){continue;}
  let receipt=json!({"actualPreviouslyVerifiedAnonymousGrammarOrderDigest":row["digest"],"actualOriginalGrammarOrderSource":row["originalSource"],"actualOriginalGrammarOrderSourceRoots":row["sourceRoots"],"actualPriorIndependentFullReplayDigest":row["actualPriorIndependentFullReplayDigest"],"actualSameAnonymousStructuralShape":identity,"actualPriorOrderOnlySearchProposal":true,"actualPriorOrderOnlyProposalRequiresNewSemanticReplay":true});
  let extent=crate::cognition::workspace::serialized_extent(&state)?.saturating_add(crate::cognition::workspace::serialized_extent(&receipt)?).saturating_mul(8);if used.saturating_add(extent)>memory/8{break;}used=used.saturating_add(extent);result.push((state,receipt));
 }
 // An exactly different source grammar shape can still provide an
 // independently replayed relation between its anonymous constituents.
 // Do not wait for an exhaustive retained-order scan before attempting
 // the incumbent generation; donor work is part of the actual grant.
 if remaining>0&&!c.load(Ordering::Acquire){
  let rows=transfer_rows(s,&structural)?;let row_count=rows.len();let scan_allowance=remaining/3;let mut scanned=0u64;let mut donors=Vec::new();
  for row in rows{if scanned>=scan_allowance||c.load(Ordering::Acquire){break;}scanned+=1;if row["shapeDigest"]!=identity&&authorized(s,row,&availability){donors.push(row);}}
  remaining=remaining.saturating_sub(scanned);
  for (state,mut receipt) in productive_order::proposals(s,p,&donors,memory.saturating_sub(used),&mut remaining,c)?{if scanned<row_count as u64{receipt["actualIncompleteOptionalDonorSearch"]=json!(true);}
   if !seen.insert(state.orders.clone()){continue;}let extent=crate::cognition::workspace::serialized_extent(&state)?.saturating_add(crate::cognition::workspace::serialized_extent(&receipt)?).saturating_mul(8);if used.saturating_add(extent)>memory/8{break;}used=used.saturating_add(extent);result.push((state,receipt));
  }
 }
 Ok((result,budget.saturating_sub(remaining)))
}
pub(super) fn remember(s:&mut Interaction,value:&Value,grant:&Value)->Result<(),String>{
 if !registered_utterance(&s.source)||value["realizer"]!=SCHEMA_REALIZER||value["actualCompleteOriginalSourceScopePreserved"]!=true||value["actualNoCompetingCompleteGeneratedMeaningAmongExaminedNativeAlternatives"]!=true||value["actualIndependentGeneratedWholeClauseReplays"].as_array().is_none_or(|v|v.is_empty()||v.iter().any(|r|r["actualIndependentWholeClauseCanonicalReplay"]!=true)){return Ok(());}
 let structural=&value["actualAnonymousCanonicalGrammarShape"];let order=&value["actualQualifiedConstituentOrder"];let Some(_)=order.as_array()else{return Ok(());};let identity=shape_pin(structural)?;if value["actualAnonymousCanonicalGrammarShapeDigest"]!=identity{return Ok(());}
 let mut source_roots=BTreeSet::from([s.source.clone()]);if let Ok(atom)=decode::<Atom>(&value["actualOriginalCanonicalReplyAtom"],"actual canonical grammar proof source"){if atom.validate(true).is_ok(){if let Some(f)=s.knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),s.time).find(|b|b.atom==atom&&!b.epistemic.conditional()){source_roots.extend(f.sources.iter().cloned());}}}
 let ordinal=s.discourse[FIELD]["nextObservationOrdinal"].as_u64().unwrap_or(0).saturating_add(1);let mut record=json!({"schema":SCHEMA,"actualOrderObservationOrdinal":ordinal,"shapeDigest":identity,"anonymousStructuralShape":structural,"actualPreviouslyVerifiedConstituentOrder":order,"originalSource":s.source,"originalSourceOffset":s.source_text_origin_offset,"originalSourceByteLength":s.text.len(),"originalSourceTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"projectIdentity":super::super::super::super::meaning_context::project_identity(s),"actualPriorIndependentFullReplayDigest":digest("control.native-canonical-grammar-replay-observation",&value["actualIndependentGeneratedWholeClauseReplays"])?,"sourceRoots":source_roots,"actualNoOriginalReplyTextOrConceptValuesRetained":true,"actualPriorOrderIsNotAnAnswer":true,"externalEffectsAuthorized":false});
 let topo=&value["actualAnonymousProductiveConstituentTopology"];if productive_order::valid_topology(structural,topo){record["actualAnonymousProductiveConstituentTopology"]=topo.clone();}
 record["digest"]=json!(pin(&record)?);let mut prior=rows(s).into_iter().cloned().collect::<Vec<_>>();prior.sort_by_key(|r|std::cmp::Reverse(r["actualOrderObservationOrdinal"].as_u64().unwrap_or(0)));prior.retain(|v|v["originalSource"]!=s.source||v["originalSourceOffset"]!=record["originalSourceOffset"]||v["shapeDigest"]!=record["shapeDigest"]||v["actualPreviouslyVerifiedConstituentOrder"]!=record["actualPreviouslyVerifiedConstituentOrder"]);prior.insert(0,record);
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let old=crate::cognition::workspace::serialized_extent(&s.discourse[FIELD])?;let baseline=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(4).saturating_sub(old.saturating_mul(4));let limit=memory.saturating_sub(baseline).saturating_div(16).max(old);let mut used=0u64;prior.retain(|r|{let extent=crate::cognition::workspace::serialized_extent(r).unwrap_or(u64::MAX);if used.saturating_add(extent)<=limit{used=used.saturating_add(extent);true}else{false}});
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=index(prior,ordinal);Ok(())
}
const SCHEMA_REALIZER:&str="asterion.control.canonical-scoped-surface/1";
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{rows(s).into_iter().flat_map(|r|r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{index(rows(s).into_iter().filter(|r|r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|root|!removed.contains(root))).cloned().collect::<Vec<_>>(),s.discourse[FIELD]["nextObservationOrdinal"].as_u64().unwrap_or(0))}
