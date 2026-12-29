//! Compositional owner-acquired concept definitions. A definition body may
//! refer to an earlier explicit owner concept, whose stable semantic
//! identity is distinct from its current definition version. Expand the
//! source-owned expression graph with exact role substitutions; account
//! for every original query role and never treat a recursive or withdrawn
//! definition as an unconditional inferred relation.
use super::*;
const SCHEMA:&str="asterion.control.source-owner-definition-closure/1";
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Task{atom:Atom,root_ordinal:usize,path:Vec<String>,parent:Option<String>,child_ordinal:usize,reference:Value}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Cursor{schema:String,source:String,text_sha:String,source_offset:u64,catalog:String,original:Vec<Atom>,agenda:std::collections::VecDeque<Task>,actual_edges:Vec<Value>,actual_reused_subexpressions:Vec<Value>,memo:BTreeMap<String,String>,actual_records:BTreeMap<String,Value>,actual_leaves:Vec<Value>,leaf_atoms:Vec<Atom>,unresolved:Vec<Value>,work:u64}
#[derive(Clone)]
struct Catalog<'a>{identity:String,active:Vec<&'a Value>,visible:BTreeSet<String>,history:BTreeMap<String,&'a Value>,acyclic:BTreeSet<String>}
impl<'a> Catalog<'a>{
 fn acquire(s:&'a Interaction)->Result<Self,String>{
  let mut history=BTreeMap::new();for row in s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(r)){if let Some(id)=row["digest"].as_str(){history.insert(id.into(),row);}}let active=super::all_active_rows(s).into_iter().filter(|r|r["explicitDefinition"]==true&&r["partOfSpeech"]=="verb"&&super::scoped_symbol_unambiguous(s,r)).collect::<Vec<_>>();let visible=super::active_rows(s).into_iter().filter_map(|r|r["digest"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
  let identity=digest("control.owner-lexical-definition-source-catalog",&json!([active.iter().map(|r|json!([r["semanticPredicate"],r["originalSource"],r["digest"]])).collect::<Vec<_>>(),history.keys().collect::<Vec<_>>(),visible,super::super::super::meaning_context::project_identity(s)]))?;
  // Sink elimination identifies only source concept subgraphs whose
  // explicit nested owner references cannot enter a recursion. Diamond
  // expansions in that part may share exact semantic state; cyclic
  // branches retain path-qualified uncertainty.
  let mut dependencies=BTreeMap::<String,BTreeSet<String>>::new();for row in &active{let Some(concept)=row["semanticPredicate"].as_str()else{continue;};let refs=row["actualSourceDefinitionProgram"]["actualConstituentOwnerDefinitionRefs"].as_array().into_iter().flatten().filter_map(|r|r["semanticPredicate"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();dependencies.insert(concept.into(),refs);}
  let known=dependencies.keys().cloned().collect::<BTreeSet<_>>();let mut reverse=BTreeMap::<String,BTreeSet<String>>::new();for (concept,refs) in dependencies.iter_mut(){refs.retain(|r|known.contains(r));for target in refs.iter(){reverse.entry(target.clone()).or_default().insert(concept.clone());}}
  let mut queue=dependencies.iter().filter(|(_,r)|r.is_empty()).map(|(k,_)|k.clone()).collect::<std::collections::VecDeque<_>>();let mut acyclic=BTreeSet::new();while let Some(node)=queue.pop_front(){if !acyclic.insert(node.clone()){continue;}for predecessor in reverse.get(&node).into_iter().flatten(){if let Some(refs)=dependencies.get_mut(predecessor){refs.remove(&node);if refs.is_empty(){queue.push_back(predecessor.clone());}}}}
  Ok(Self{identity,active,visible,history,acyclic})
 }
 fn exact(&self,predicate:&str)->Vec<&Value>{let exact=self.active.iter().copied().filter(|r|r["semanticPredicate"]==predicate).collect::<Vec<_>>();if !exact.is_empty(){return exact;}self.active.iter().copied().filter(|r|r["digest"].as_str().is_some_and(|id|self.visible.contains(id))&&((lexical_language(r)=="en"&&r["lexicalLabel"]==predicate)||predicate.split_once(':').is_some_and(|(l,w)|l==lexical_language(r)&&r["lexicalLabel"]==w))).collect()}
 fn historical_ref(&self,reference:&Value)->Option<&Value>{
  if reference["actualOriginalOwnerConceptReference"]!=true||reference["actualSourceRoleArity"]!=2{return None;}let row=*self.history.get(reference["originalDefinitionDigest"].as_str()?)?;
  (row["originalSource"]==reference["originalDefinitionSource"]&&row["semanticPredicate"]==reference["semanticPredicate"]&&lexical_language(row)==reference["originalDefinitionLanguage"].as_str()?&&row["explicitDefinition"]==true).then_some(row)
 }
 /// The original referenced source remains admitted. A newer definition
 /// for that stable semantic identity is usable only through its actual
 /// retained supersession chain. Deleting any required revision breaks
 /// that chain rather than resurrecting an unrelated lexical meaning.
 fn current_version(&self,reference:&Value)->Option<(&Value,Vec<Value>)>{
  let original=self.historical_ref(reference)?;let active=self.active.iter().copied().filter(|r|r["semanticPredicate"]==original["semanticPredicate"]&&lexical_language(r)==lexical_language(original)).collect::<Vec<_>>();let [current]=active.as_slice()else{return None;};
  let mut row=*current;let mut visited=BTreeSet::new();let mut chain=Vec::new();loop{let digest=row["digest"].as_str()?;if !visited.insert(digest.to_owned()){return None;}chain.push(json!({"definitionDigest":row["digest"],"originalSource":row["originalSource"],"semanticPredicate":row["semanticPredicate"]}));if digest==reference["originalDefinitionDigest"].as_str()?{return Some((*current,chain));}
   let previous=row["supersededOwnerLexicalDigest"].as_str().filter(|v|!v.is_empty()).and_then(|id|self.history.get(id).copied());
   let previous=if let Some(prev)=previous{prev}else{let old_source=row["supersededOwnerLexicalSource"].as_str()?;let matches=self.history.values().copied().filter(|r|r["originalSource"]==old_source&&r["semanticPredicate"]==row["semanticPredicate"]&&lexical_language(r)==lexical_language(row)).collect::<Vec<_>>();let [prev]=matches.as_slice()else{return None;};*prev};
   if previous["semanticPredicate"]!=original["semanticPredicate"]||lexical_language(previous)!=lexical_language(original)||super::record_scope(previous)!=super::record_scope(original)||row["supersededOwnerLexicalSource"]!=previous["originalSource"]{return None;}row=previous;
  }
 }
}
fn source_record_receipt(record:&Value)->Result<Value,String>{Ok(json!({"definitionDigest":record["digest"],"originalSource":record["originalSource"],"semanticPredicate":record["semanticPredicate"],"language":lexical_language(record),"actualSourceProjectIdentity":record["actualSourceProjectIdentity"],"originalUtteranceByteSpan":record["originalUtteranceByteSpan"],"actualOriginalOwnerUtteranceSha256":asterion_store::persistence::hash(record["originalOwnerUtterance"].as_str().unwrap_or("").as_bytes()),"actualSourceDefinitionProgramDigest":if record["actualSourceDefinitionProgram"].is_object(){json!(digest("control.source-owner-definition-program-evidence",&record["actualSourceDefinitionProgram"])?)}else{Value::Null},"actualLegacyRoleDefinitionDigest":if record["definedTargetRelationCandidates"].is_array(){json!(digest("control.source-owner-legacy-role-definition-evidence",&record["definedTargetRelationCandidates"])?)}else{Value::Null},"actualSourceRecordRetainedSeparately":true}))}
fn task_key(task:&Task)->Result<String,String>{digest("control.source-owner-definition-expansion-task",&json!(task))}
fn sharing_key(catalog:&Catalog<'_>,task:&Task,definition:&Value)->Result<Option<String>,String>{let Some(concept)=definition["semanticPredicate"].as_str()else{return Ok(None);};if !catalog.acyclic.contains(concept){return Ok(None);}Ok(Some(digest("control.owner-definition-shared-semantic-subexpression",&json!([task.atom,definition["digest"],task.reference]))?))}
fn normalized_leaves(atoms:&[Atom])->Vec<Atom>{let mut result=vec![];for atom in atoms{if !result.contains(atom){result.push(atom.clone());}}result}
fn legacy_expand(record:&Value,atom:&Atom)->Option<Vec<Atom>>{
 if record["actualDefinitionRoleScopeUnresolved"]==true||!record["actualSourceDefinitionProgram"].is_null(){return None;}
 let targets=record["definedTargetRelationCandidates"].as_array().into_iter().flatten().filter(|v|v["arity"].as_u64()==Some(atom.arguments.len()as u64)).filter_map(|v|v["targetPredicate"].as_str()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();let [predicate]=targets.as_slice()else{return None;};Some(vec![Atom{predicate:(*predicate).into(),arguments:atom.arguments.clone(),negative:atom.negative}])
}
fn expand(record:&Value,atom:&Atom)->Result<Option<super::definition_program::Expansion>,String>{if record["actualSourceDefinitionProgram"].is_object(){super::definition_program::expand_scoped(record,atom)}else{Ok(legacy_expand(record,atom).map(|atoms|super::definition_program::Expansion{atoms,operator:"all".into(),guard_count:0,guarded_negation:false}))}}
fn nested_ref(record:&Value,atom:&Atom)->Option<Value>{
 let rows=record["actualSourceDefinitionProgram"]["actualConstituentOwnerDefinitionRefs"].as_array()?;let refs=rows.iter().filter(|r|r["semanticPredicate"]==atom.predicate).collect::<Vec<_>>();let first=*refs.first()?;if refs.iter().any(|r|*r!=first){return Some(json!({"actualCompetingOwnerConceptReferences":refs,"semanticPredicate":atom.predicate}));}Some(first.clone())
}
enum Step<'a>{Leaf{reason:Option<Value>},Expand{definition:&'a Value,components:super::definition_program::Expansion,chain:Vec<Value>}}
fn evaluate<'a>(catalog:&'a Catalog<'_>,task:&Task)->Result<Step<'a>,String>{
 let reason=|kind:&str,detail:Value|Step::Leaf{reason:Some(json!({"kind":kind,"actualSourceAtomRetained":task.atom,"actualDefinitionPath":task.path,"detail":detail,"absenceIsFalse":false}))};
 let (record,chain)=if !task.reference.is_null(){
  let Some((record,chain))=catalog.current_version(&task.reference)else{return Ok(reason("original-definition-reference-not-currently-supported",task.reference.clone()));};if task.atom.predicate!=record["semanticPredicate"].as_str().unwrap_or(""){return Ok(reason("original-definition-reference-role-identity-changed",task.reference.clone()));}(record,chain)
 }else if task.parent.is_none(){
  let candidates=catalog.exact(&task.atom.predicate);if candidates.is_empty(){return Ok(Step::Leaf{reason:None});}let [record]=candidates.as_slice()else{return Ok(reason("competing-owner-lexical-definitions",json!(candidates.iter().map(|r|json!([r["semanticPredicate"],r["originalSource"],r["digest"]])).collect::<Vec<_>>())));};(*record,vec![json!({"definitionDigest":record["digest"],"originalSource":record["originalSource"],"semanticPredicate":record["semanticPredicate"]})])
 }else{
  // A native lexical constituent in an older definition is not silently
  // redefined by a later unrelated owner homonym. Only the exact prior
  // owner concept references acquired in the original body are recursive.
  if task.atom.predicate.starts_with("owner-lexeme:"){return Ok(reason("owner-concept-reference-unestablished",json!({"predicate":task.atom.predicate})));}return Ok(Step::Leaf{reason:None});
 };
 let Some(concept)=record["semanticPredicate"].as_str()else{return Ok(reason("definition-concept-identity-unestablished",Value::Null));};
 if task.path.iter().any(|p|p==concept){return Ok(reason("recursive-source-definition-not-well-founded",json!({"actualRepeatedOwnerConceptIdentity":concept,"actualCurrentDefinitionSource":record["originalSource"],"actualDefinitionVersionChain":chain})));}
 let Some(components)=expand(record,&task.atom)?else{return Ok(reason("definition-role-or-operator-scope-unresolved",json!({"actualCurrentDefinitionSource":record["originalSource"],"actualDefinitionDigest":record["digest"],"actualNegatedOriginalRelation":task.atom.negative,"actualDefinitionVersionChain":chain})));};
 if components.atoms.is_empty(){return Ok(reason("empty-definition-expression",Value::Null));}
 Ok(Step::Expand{definition:record,components,chain})
}
fn root_projection(original:&[Atom],edges:&[Value],leaves:&[Value],reused:&[Value])->Result<Vec<Value>,String>{
 let mut scoped=BTreeSet::new();let mut children=BTreeMap::<String,Vec<String>>::new();for row in edges{let id=row["actualTaskIdentity"].as_str().ok_or("E_INTEGRITY: definition expansion edge identity")?;let links=decode::<Vec<String>>(&row["actualChildTaskIdentities"],"actual definition expression children")?;if row["actualDefinitionBodyOperator"]=="any"||row["actualDefinitionNegationRestrictedToRoleDomain"]==true{scoped.insert(id.to_owned());}if children.insert(id.into(),links).is_some(){return Err("E_INTEGRITY: duplicate source definition edge".into());}}
 for row in reused{let id=row["actualTaskIdentity"].as_str().ok_or("E_INTEGRITY: shared definition state identity")?;let target=row["actualReusedExpansionTaskIdentity"].as_str().ok_or("E_INTEGRITY: shared definition state target")?;if children.insert(id.into(),vec![target.into()]).is_some(){return Err("E_INTEGRITY: duplicate shared source definition state".into());}}
 let mut terminal=BTreeMap::<String,(&Value,bool)>::new();for row in leaves{let id=row["actualTaskIdentity"].as_str().ok_or("E_INTEGRITY: definition leaf identity")?;if terminal.insert(id.into(),(&row["actualUnexpandedLeafAtom"],!row["actualUnresolvedDefinitionScope"].is_null())).is_some(){return Err("E_INTEGRITY: duplicate source definition leaf".into());}}
 let mut result=Vec::new();for (i,atom) in original.iter().enumerate(){let root=Task{atom:atom.clone(),root_ordinal:i,path:vec![],parent:None,child_ordinal:i,reference:Value::Null};let mut agenda=std::collections::VecDeque::from([task_key(&root)?]);let mut seen=BTreeSet::new();let mut atoms=vec![];let mut uncertain=false;let mut nonconj=false;
  while let Some(id)=agenda.pop_front(){nonconj|=scoped.contains(&id);if !seen.insert(id.clone()){continue;}if let Some(next)=children.get(&id){agenda.extend(next.iter().cloned());}else if let Some((leaf,gap))=terminal.get(&id){let atom=decode::<Atom>(leaf,"actual definition root constituent")?;if !atoms.contains(&atom){atoms.push(atom);}uncertain|=*gap;}else{return Err("E_INTEGRITY: source definition expression node missing".into());}}
  if atoms.is_empty(){return Err("E_SCOPE: empty owner definition root expression".into());}
  if nonconj{result.push(json!({"actualOriginalRootOrdinal":i,"actualOriginalOwnerQueryAtom":atom,"actualConstituentDependencyAtoms":atoms,"actualRootDefinitionScopeComplete":!uncertain,"actualOriginalRootExpressionOperator":"scoped-dag","actualRootTaskIdentity":task_key(&root)?,"absenceIsFalse":false}));}else{result.push(json!({"actualOriginalRootOrdinal":i,"actualOriginalOwnerQueryAtom":atom,"actualConjunctiveLeafAtoms":atoms,"actualRootDefinitionScopeComplete":!uncertain,"actualOriginalRootExpressionOperator":"all","absenceIsFalse":false}));}
 }
 Ok(result)
}
pub(super) fn source_catalog_matches(s:&Interaction,receipt:&Value)->Result<bool,String>{let body=&receipt["body"];let catalog=Catalog::acquire(s)?;Ok(body["schema"]==SCHEMA&&receipt["digest"]==digest("control.source-owner-definition-closure-receipt",body)?&&body["actualOriginalSourceCatalogDigest"]==catalog.identity)}
impl Cursor{
 pub(super) fn begin(s:&Interaction,original:&[Atom])->Result<Option<Self>,String>{let catalog=Catalog::acquire(s)?;if original.is_empty()||original.iter().all(|atom|catalog.exact(&atom.predicate).is_empty()){return Ok(None);}
  let agenda=original.iter().enumerate().map(|(i,a)|Task{atom:a.clone(),root_ordinal:i,path:vec![],parent:None,child_ordinal:i,reference:Value::Null}).collect();
  Ok(Some(Self{schema:SCHEMA.into(),source:s.source.clone(),text_sha:asterion_store::persistence::hash(s.text.as_bytes()),source_offset:s.source_text_origin_offset,catalog:catalog.identity,original:original.to_vec(),agenda,actual_edges:vec![],actual_reused_subexpressions:vec![],memo:BTreeMap::new(),actual_records:BTreeMap::new(),actual_leaves:vec![],leaf_atoms:vec![],unresolved:vec![],work:0}))
 }
 pub(super) fn work(&self)->u64{self.work}
 pub(super) fn complete(&self)->bool{self.agenda.is_empty()}
 pub(super) fn advance(&mut self,s:&Interaction,maximum:u64,memory:u64,c:&AtomicBool)->Result<Value,String>{
  let catalog=Catalog::acquire(s)?;if self.schema!=SCHEMA||self.catalog!=catalog.identity||self.source!=s.source||self.text_sha!=asterion_store::persistence::hash(s.text.as_bytes())||self.source_offset!=s.source_text_origin_offset{return Err("E_CONTINUATION: actual owner definition source catalog changed".into());}
  self.advance_catalog(&catalog,maximum,memory,c)
 }
 fn advance_catalog(&mut self,catalog:&Catalog<'_>,maximum:u64,memory:u64,c:&AtomicBool)->Result<Value,String>{
  let start=self.work;let mut resident=crate::cognition::workspace::serialized_extent(self)?.saturating_mul(8);
  while self.work-start<maximum{if c.load(Ordering::Acquire){return Ok(json!({"kind":"interrupted","actualDefinitionExpansionWorkRetained":true}));}let Some(task)=self.agenda.front().cloned()else{return Ok(Value::Null);};let task_identity=task_key(&task)?;
   match evaluate(catalog,&task)?{
    Step::Leaf{reason}=>{let leaf=json!({"actualExpansionTask":task,"actualTaskIdentity":task_identity,"actualUnexpandedLeafAtom":task.atom,"actualUnresolvedDefinitionScope":reason});let extra=crate::cognition::workspace::serialized_extent(&leaf)?.saturating_mul(16).saturating_add(512);if resident.saturating_add(extra)>memory{return Ok(json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(extra),"actualDefinitionExpansionWorkRetained":true}));}
     resident=resident.saturating_add(extra);if let Some(reason)=reason{self.unresolved.push(reason);}if !self.leaf_atoms.contains(&task.atom){self.leaf_atoms.push(task.atom.clone());}self.actual_leaves.push(leaf);self.agenda.pop_front();}
    Step::Expand{definition,components,chain}=>{
     let shared=sharing_key(catalog,&task,definition)?;
     if let Some((key,previous))=shared.as_ref().and_then(|k|self.memo.get(k).map(|p|(k,p))){
      let reuse=json!({"actualExpansionTask":task,"actualTaskIdentity":task_identity,"actualSharedSemanticState":key,"actualReusedExpansionTaskIdentity":previous,"actualExactSameRoleAndDefinitionVersion":true,"actualOriginalScopeDependencyRetained":true});
      let extra=crate::cognition::workspace::serialized_extent(&reuse)?.saturating_mul(12).saturating_add(256);if resident.saturating_add(extra)>memory{return Ok(json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(extra),"actualDefinitionExpansionWorkRetained":true}));}
      resident=resident.saturating_add(extra);self.actual_reused_subexpressions.push(reuse);self.agenda.pop_front();self.work=self.work.saturating_add(1);continue;
     }
     let concept=definition["semanticPredicate"].as_str().ok_or("E_INTEGRITY: source owner concept identity")?.to_owned();let mut path=task.path.clone();path.push(concept);
     let children=components.atoms.iter().enumerate().map(|(i,atom)|Task{atom:atom.clone(),root_ordinal:task.root_ordinal,path:path.clone(),parent:Some(task_identity.clone()),child_ordinal:i,reference:nested_ref(&definition,atom).unwrap_or_default()}).collect::<Vec<_>>();
     let definition_ref=json!({"digest":definition["digest"],"originalSource":definition["originalSource"],"semanticPredicate":definition["semanticPredicate"]});
     let mut edge=json!({"actualExpansionTask":task,"actualTaskIdentity":task_identity,"actualOriginalOwnerLexicalAtom":task.atom,"actualConstituentQueryAtoms":components.atoms,"actualOwnerDefinition":definition_ref,"actualDefinitionVersionChain":chain,"actualChildTaskIdentities":children.iter().map(task_key).collect::<Result<Vec<_>,_>>()?,"actualRootOriginalQueryOrdinal":task.root_ordinal,"actualExactRoleBindingsPreserved":true,"originalRoleBindingPreserved":true});
     if components.operator!="all"||components.guarded_negation||components.guard_count>0{edge["actualDefinitionBodyOperator"]=json!(components.operator);edge["actualDefinitionRoleGuardCount"]=json!(components.guard_count);edge["actualDefinitionNegationRestrictedToRoleDomain"]=json!(components.guarded_negation);}
     let mut records=Vec::new();let mut record_extent=0u64;for version in &chain{let id=version["definitionDigest"].as_str().ok_or("E_INTEGRITY: nested definition version")?;if self.actual_records.contains_key(id){continue;}let row=*catalog.history.get(id).ok_or("E_CONTINUATION: source definition version lost")?;let receipt=source_record_receipt(row)?;record_extent=record_extent.saturating_add(crate::cognition::workspace::serialized_extent(&receipt)?);records.push((id.to_owned(),receipt));}
     let extra=crate::cognition::workspace::serialized_extent(&edge)?.saturating_add(crate::cognition::workspace::serialized_extent(&children)?).saturating_add(record_extent).saturating_mul(12).saturating_add(512);if resident.saturating_add(extra)>memory{return Ok(json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(extra),"actualDefinitionExpansionWorkRetained":true}));}
     resident=resident.saturating_add(extra);if let Some(key)=shared{self.memo.insert(key,task_identity.clone());}for (id,row)in records{self.actual_records.insert(id,row);}self.actual_edges.push(edge);self.agenda.pop_front();self.agenda.extend(children);
    }
   }self.work=self.work.saturating_add(1);
  }
  Ok(if self.complete(){Value::Null}else{json!({"kind":"renewable-work-grant","actualDefinitionExpansionWorkRetained":true})})
 }
 pub(super) fn receipt(&self)->Result<Value,String>{if !self.complete(){return Err("E_CONTINUATION: definition expansion unfinished".into());}
  let root_scopes=root_projection(&self.original,&self.actual_edges,&self.actual_leaves,&self.actual_reused_subexpressions)?;let body=json!({"schema":SCHEMA,"actualRootExpressionScopes":root_scopes,"actualOriginalQuery":self.original,"actualExpandedQuery":self.leaf_atoms,"actualDefinitionWitnesses":self.actual_edges,"actualReusedDefinitionSubexpressions":self.actual_reused_subexpressions,"actualDefinitionSourceRecords":self.actual_records,"actualDefinitionLeafScopes":self.actual_leaves,"actualDefinitionClosureUnresolvedScopes":self.unresolved,"actualDefinitionClosureFullyEstablished":self.unresolved.is_empty()&&!self.actual_edges.is_empty(),"actualOriginalSourceCatalogDigest":self.catalog,"actualDefinitionWork":self.work,"actualAllOriginalSourceTasksAccountedFor":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
  Ok(json!({"body":body,"digest":digest("control.source-owner-definition-closure-receipt",&body)?}))
 }
}
/// Source graph admission independently replays the exact original finite
/// expansion ledger without performing current world proof or searching
/// alternative lexical content. Each recorded task is accounted for once.
pub(super) fn validate(s:&Interaction,receipt:&Value)->Result<Option<(Vec<Atom>,Vec<Value>,Vec<Value>)>,String>{if receipt["body"]["actualRootExpressionScopes"].as_array().is_some_and(|rows|rows.iter().any(|r|r["actualOriginalRootExpressionOperator"]=="scoped-dag")){return Ok(None);}validate_scoped(s,receipt)}
pub(super) fn validate_scoped(s:&Interaction,receipt:&Value)->Result<Option<(Vec<Atom>,Vec<Value>,Vec<Value>)>,String>{
 let body=&receipt["body"];if body["schema"]!=SCHEMA||receipt["digest"]!=digest("control.source-owner-definition-closure-receipt",body)?||body["worldFactsAsserted"]!=false{return Ok(None);}
 let original=decode::<Vec<Atom>>(&body["actualOriginalQuery"],"actual original definition query")?;let catalog=Catalog::acquire(s)?;if body["actualOriginalSourceCatalogDigest"]!=catalog.identity{return Ok(None);}
 let mut tasks=original.iter().enumerate().map(|(i,a)|Task{atom:a.clone(),root_ordinal:i,path:vec![],parent:None,child_ordinal:i,reference:Value::Null}).collect::<std::collections::VecDeque<_>>();
 let edges=body["actualDefinitionWitnesses"].as_array().ok_or("E_INTEGRITY: source definition expansion edge ledger")?;let leaves=body["actualDefinitionLeafScopes"].as_array().ok_or("E_INTEGRITY: source definition expansion leaf ledger")?;let reuse=body["actualReusedDefinitionSubexpressions"].as_array().ok_or("E_INTEGRITY: shared source definition subexpression ledger")?;let mut memo=BTreeMap::<String,String>::new();let mut reused_index=0;let mut edge_index=0;let mut leaf_index=0;let mut atoms=vec![];let mut records=BTreeMap::<String,Value>::new();let mut unresolved=vec![];
 while let Some(task)=tasks.pop_front(){let identity=task_key(&task)?;match evaluate(&catalog,&task)?{
  Step::Leaf{reason}=>{let Some(row)=leaves.get(leaf_index)else{return Ok(None);};leaf_index+=1;if row["actualTaskIdentity"]!=identity||row["actualExpansionTask"]!=json!(task)||row["actualUnexpandedLeafAtom"]!=json!(task.atom)||row["actualUnresolvedDefinitionScope"]!=json!(reason){return Ok(None);}atoms.push(task.atom.clone());if let Some(r)=reason{unresolved.push(r);}}
  Step::Expand{definition,components,chain}=>{let shared=sharing_key(&catalog,&task,definition)?;if let Some((key,previous))=shared.as_ref().and_then(|k|memo.get(k).map(|p|(k,p))){let Some(row)=reuse.get(reused_index)else{return Ok(None);};reused_index+=1;if row["actualTaskIdentity"]!=identity||row["actualExpansionTask"]!=json!(task)||row["actualSharedSemanticState"]!=*key||row["actualReusedExpansionTaskIdentity"]!=*previous{return Ok(None);}continue;}if let Some(key)=shared{memo.insert(key,identity.clone());}let Some(row)=edges.get(edge_index)else{return Ok(None);};edge_index+=1;if row["actualTaskIdentity"]!=identity||row["actualExpansionTask"]!=json!(task)||row["actualOwnerDefinition"]!=json!({"digest":definition["digest"],"originalSource":definition["originalSource"],"semanticPredicate":definition["semanticPredicate"]})||row["actualConstituentQueryAtoms"]!=json!(components.atoms)||row["actualDefinitionBodyOperator"].as_str().unwrap_or("all")!=components.operator||row["actualDefinitionNegationRestrictedToRoleDomain"].as_bool().unwrap_or(false)!=components.guarded_negation||(components.operator!="all"||components.guarded_negation||row["actualDefinitionRoleGuardCount"].is_number()||components.guard_count>0&&body["actualRootExpressionScopes"].as_array().is_some_and(|rows|rows.iter().any(|r|r["actualOriginalRootExpressionOperator"]=="scoped-dag")))&&row["actualDefinitionRoleGuardCount"].as_u64()!=Some(components.guard_count as u64)||row["actualDefinitionVersionChain"]!=json!(chain){return Ok(None);}
   let Some(concept)=definition["semanticPredicate"].as_str()else{return Ok(None);};let mut path=task.path.clone();path.push(concept.into());let children=components.atoms.iter().enumerate().map(|(i,atom)|Task{atom:atom.clone(),root_ordinal:task.root_ordinal,path:path.clone(),parent:Some(identity.clone()),child_ordinal:i,reference:nested_ref(&definition,atom).unwrap_or_default()}).collect::<Vec<_>>();
   if row["actualChildTaskIdentities"]!=json!(children.iter().map(task_key).collect::<Result<Vec<_>,_>>()?){return Ok(None);}tasks.extend(children);
   for version in chain{let Some(id)=version["definitionDigest"].as_str()else{return Ok(None);};let Some(record)=catalog.history.get(id).copied()else{return Ok(None);};if body["actualDefinitionSourceRecords"][id]!=source_record_receipt(record)?{return Ok(None);}records.insert(id.to_owned(),record.clone());}
  }
 }}
 let atoms=normalized_leaves(&atoms);if body["actualRootExpressionScopes"]!=json!(root_projection(&original,edges,leaves,reuse)?)||body["actualDefinitionWork"].as_u64()!=Some((edges.len()+leaves.len()+reuse.len())as u64)||edge_index!=edges.len()||leaf_index!=leaves.len()||reused_index!=reuse.len()||body["actualDefinitionSourceRecords"].as_object().is_none_or(|v|v.len()!=records.len())||body["actualExpandedQuery"]!=json!(atoms)||body["actualDefinitionClosureUnresolvedScopes"]!=json!(unresolved)||body["actualDefinitionClosureFullyEstablished"]!=json!(unresolved.is_empty()&&!edges.is_empty()){return Ok(None);}
 Ok(Some((atoms,records.into_values().collect(),unresolved)))
}

pub(super) fn root_ids(original:&[Atom])->Result<Vec<String>,String>{original.iter().enumerate().map(|(i,a)|task_key(&Task{atom:a.clone(),root_ordinal:i,path:vec![],parent:None,child_ordinal:i,reference:Value::Null})).collect()}
