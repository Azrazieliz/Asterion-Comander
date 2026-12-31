//! Native finite-clause composition. Original clause leaves retain their own
//! complete role/quantifier interpretation, and the dependency attachment
//! tree determines candidate logical scope, not word-order rewriting.
//! Four-valued support/refutation is computed independently for every reading.
use super::*;
#[path="composed_scope/contextual_quantifier.rs"] mod contextual_quantifier;
#[path="composed_scope/source_rules.rs"] mod source_rules;
#[path="composed_scope/flat_query.rs"] mod flat_query;
#[path="composed_scope/binding_delivery.rs"] mod binding_delivery;
#[path="composed_scope/binding_proof.rs"] mod binding_proof;
#[path="composed_scope/scope_surface.rs"] mod scope_surface;


#[derive(Clone,Serialize,Deserialize)]
#[serde(tag="kind",rename_all="kebab-case")]
enum Expr{
 Ground{atoms:Vec<Atom>,evidence:Value},
 /// Open answer roles remain local to the independently parsed source
 /// clause. A variable question is neither a factual conjunct nor an
 /// existential assertion; it has its own projection and exact receipts.
 BindingQuery{atoms:Vec<Atom>,act:String,excluded:Value,evidence:Value,source_surface:String},
 Quantified{reading:Value,source_surface:String},
 Event{atoms:Vec<Atom>,evidence:Value,source_surface:String},
 All{children:Vec<Expr>,source_operator:Value},
 Any{children:Vec<Expr>,source_operator:Value},
 Given{guard:Box<Expr>,then:Box<Expr>,source_operator:Value},
 Not{child:Box<Expr>,source_operator:Value},
 Unresolved{children:Vec<Expr>,source_operator:Value},
}
impl Expr{
 fn semantic_key(&self)->Value{match self{
  Self::Ground{atoms,..}=>json!(["ground",atoms]),
  Self::BindingQuery{atoms,act,excluded,..}=>json!(["binding-query",atoms,act,excluded]),
  Self::Quantified{reading:r,..}=>json!(["quantifier",r["quantifier"],r["premises"],r["conclusion"],r["quantifierScope"]["quantifierOperatorNegated"],r["temporalScope"]]),
  Self::Event{atoms,evidence,..}=>json!(["event",atoms,evidence["actualUnresolvedEventDescriptions"],evidence["originalSourceEventReading"]["relation"],evidence["originalSourceEventReading"]["left"]["signature"],evidence["originalSourceEventReading"]["right"]["signature"]]),
  Self::All{children,..}|Self::Any{children,..}=>{let mut keys=children.iter().map(Self::semantic_key).collect::<Vec<_>>();keys.sort_by_key(Value::to_string);keys.dedup();json!([if matches!(self,Self::All{..}){"all"}else{"any"},keys])},
  Self::Given{guard,then,..}=>json!(["given",guard.semantic_key(),then.semantic_key()]),
  Self::Not{child,..}=>json!(["not",child.semantic_key()]),
  Self::Unresolved{children,source_operator}=>json!(["unresolved",children.iter().map(Self::semantic_key).collect::<Vec<_>>(),source_operator])
 }}
}
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn role(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
pub(super) fn original_operator(language:&str,n:&Value)->Option<&'static str>{
 if role(n)!="cc"||n["partOfSpeech"]!="CCONJ"{return None;}
 match(language,n["surface"].as_str()?.to_lowercase().as_str()){
  ("en","and")|("fr","et")|("de","und")=>Some("all"),
  ("en","or")|("fr","ou")|("de","oder")=>Some("any"),
  _=>None
 }
}
/// Cheap activation only for structural grammatical forms. They merely
/// authorize parsing; the acquired graph and all independent readings
/// determine whether the composed semantic path actually applies.
fn possible(text:&str)->bool{
 let words=text.split(|c:char|!c.is_alphabetic()).map(str::to_lowercase).collect::<Vec<_>>();
 words.iter().any(|w|matches!(w.as_str(),"and"|"et"|"und"|"or"|"ou"|"oder"|"if"|"si"|"falls"|"wenn"|"unless"))||
 words.iter().filter(|w|matches!(w.as_str(),"and"|"et"|"und"|"or"|"ou"|"oder"|"if"|"si"|"falls"|"wenn"|"unless")).count()>=2
}
fn quantifier(n:&Value)->bool{
 control_language_structure::role_normalization::explicitly_quantified(n)||foreign_roles::quantified_operator(n)||matches!(n["partOfSpeech"].as_str(),Some("DET"|"PRON"))&&n["tag"].as_str().is_some_and(|t|t.contains("PronType=Ind"))
}
fn project(graph:&Value,root:u64,ids:&BTreeSet<u64>)->Value{
 let mut copy=graph.clone();let mut rows=graph["tokens"].as_array().into_iter().flatten().filter(|n|id(n).is_some_and(|i|ids.contains(&i))).cloned().collect::<Vec<_>>();
 for n in &mut rows{if id(n)==Some(root){n["head"]=json!(0);n["relation"]=json!("root");}}
 copy["root"]=json!(root);copy["tokens"]=json!(rows);copy
}
fn source_surface(graph:&Value,text:&str,ids:&BTreeSet<u64>)->String{
 let mut spans=graph["tokens"].as_array().into_iter().flatten().filter(|n|id(n).is_some_and(|i|ids.contains(&i))).filter_map(|n|n["byteSpan"][0].as_u64().zip(n["byteSpan"][1].as_u64())).collect::<Vec<_>>();spans.sort_unstable();
 spans.into_iter().filter_map(|(a,b)|text.get(a as usize..b as usize)).collect::<Vec<_>>().join(" ")
}
struct Composer<'a>{
 s:&'a Interaction,model:&'a control_language_structure::StructureModel,
 pack:Option<&'a control_language_structure::multilingual_pack::Pack>,
 graph:&'a Value,scope:&'a Value,memory:u64,rank:usize,cancel:&'a AtomicBool,
 used:BTreeSet<u64>,active:BTreeSet<u64>,work:usize,max_work:usize,
}
impl Composer<'_>{
 fn charge(&mut self,units:usize)->Result<(),String>{if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: composed original scope".into());}let next=self.work.saturating_add(units.max(1));if next>self.max_work{return Err("E_SCOPE_COMPOSITION_BOUND".into());}self.work=next;Ok(())}
 fn add_candidate(&mut self,rows:&mut BTreeMap<String,Expr>,candidate:Expr,resident:&mut u64)->Result<(),String>{
  self.charge(1)?;let key=candidate.semantic_key().to_string();if rows.contains_key(&key){return Ok(());}
  let extra=crate::cognition::workspace::serialized_extent(&candidate)?.saturating_add(key.len()as u64).saturating_mul(8);if resident.saturating_add(extra)>self.memory{return Err("E_SCOPE_COMPOSITION_BOUND".into());}*resident=resident.saturating_add(extra);rows.insert(key,candidate);Ok(())
 }
 /// Parse the finite original operator sequence as a chart of source-
 /// preserving scopes. Different parenthesizations remain distinct when
 /// the original attachment leaves their logical meaning ambiguous.
 fn coordinate(&mut self,lead:Vec<Expr>,coords:Vec<(&str,Value,Vec<Expr>)>)->Result<Vec<Expr>,String>{
  if coords.is_empty(){return Ok(lead);}let homogeneous=coords.iter().all(|(op,_,_)|*op==coords[0].0);
  if homogeneous{let mut result=lead;for(op,edge,rows)in coords{let mut next=BTreeMap::new();let mut resident=0;for a in &result{for b in &rows{self.add_candidate(&mut next,combine(op,a.clone(),b.clone(),edge.clone()),&mut resident)?;}}result=next.into_values().collect();}return Ok(result);}
  let mut operands=vec![lead];let mut operators=vec![];for(op,edge,rows)in coords{operators.push((op,edge));operands.push(rows);}
  let size=operands.len();let mut chart=BTreeMap::<(usize,usize),Vec<Expr>>::new();let mut resident=0u64;for(i,rows)in operands.into_iter().enumerate(){resident=resident.saturating_add(crate::cognition::workspace::serialized_extent(&rows)?.saturating_mul(8));chart.insert((i,i+1),rows);}
  if resident>self.memory{return Err("E_SCOPE_COMPOSITION_BOUND".into());}
  for width in 2..=size{for a in 0..=size-width{let z=a+width;let mut rows=BTreeMap::new();for split in a+1..z{let(op,edge)=&operators[split-1];for l in &chart[&(a,split)]{for r in &chart[&(split,z)]{self.add_candidate(&mut rows,combine(op,l.clone(),r.clone(),edge.clone()),&mut resident)?;}}}chart.insert((a,z),rows.into_values().collect());}}
  Ok(chart.remove(&(0,size)).unwrap_or_default())
 }

 fn marker_scope(&mut self,child:u64,markers:&[Value])->Result<Option<(BTreeSet<u64>,Value)>,String>{
  let Some(clause)=self.clause(child)else{return Ok(None);};let owned=clause["ownedSourceTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
  let mut ids=markers.iter().filter_map(|m|m["originalMarker"]["tokenId"].as_u64()).collect::<BTreeSet<_>>();
  if ids.len()!=markers.len()||!ids.is_subset(&owned){return Ok(None);}
  let mut frontier=ids.iter().copied().collect::<Vec<_>>();while let Some(parent)=frontier.pop(){self.charge(1)?;
   for token in self.graph["tokens"].as_array().into_iter().flatten().filter(|n|n["head"].as_u64()==Some(parent)){
    let Some(token_id)=id(token)else{return Ok(None);};if !owned.contains(&token_id){return Ok(None);}if ids.insert(token_id){frontier.push(token_id);}
   }
  }
  let source_tokens=ids.iter().filter_map(|i|self.node(*i).cloned()).collect::<Vec<_>>();if source_tokens.len()!=ids.len(){return Ok(None);}
  let original=source_surface(self.graph,&self.s.text,&ids);Ok(Some((ids,json!({"actualOriginalOperatorTokens":source_tokens,"actualOriginalOperatorSurface":original,"actualOriginalOperatorScopeOwnedByClause":child,"actualOriginalOperatorCandidates":markers,"actualOperatorMeaningNotEstablishedByAttachmentAlone":true}))))
 }
 fn guard_scopes(&mut self,expression:&Expr,guard:&Expr,source_operator:&Value,out:&mut BTreeMap<String,Expr>,resident:&mut u64)->Result<(),String>{
  // The attachment refers to the matrix clause. Every ancestor of that
  // clause inside a coordinated scope is a possible shared guard extent;
  // no sibling-only scope is invented from source word order.
  self.add_candidate(out,Expr::Given{guard:Box::new(guard.clone()),then:Box::new(expression.clone()),source_operator:source_operator.clone()},resident)?;
  if let Expr::All{children,source_operator:op}|Expr::Any{children,source_operator:op}=expression{
   if let Some(matrix)=children.first(){let mut alternatives=BTreeMap::new();let mut local=0u64;self.guard_scopes(matrix,guard,source_operator,&mut alternatives,&mut local)?;
    for (_,part) in alternatives{let mut rows=children.clone();rows[0]=part;let candidate=if matches!(expression,Expr::All{..}){Expr::All{children:rows,source_operator:op.clone()}}else{Expr::Any{children:rows,source_operator:op.clone()}};self.add_candidate(out,candidate,resident)?;}
   }
  }Ok(())
 }
 fn shared_negation_scopes(&mut self,expression:&Expr,witness:&Value,out:&mut BTreeMap<String,Expr>,resident:&mut u64)->Result<(),String>{
  // Relocate only the independently interpreted root polarity. The
  // original negative leaf remains an alternative. An acquired source
  // operator and shared-subject coordination are required before the
  // scope may plausibly extend to an enclosing coordinate expression.
  fn affirmative_matrix(expression:&Expr)->Option<Expr>{match expression{
   Expr::Ground{atoms,evidence}=>{let [a]=atoms.as_slice()else{return None;};a.negative.then(||Expr::Ground{atoms:vec![a.opposite()],evidence:json!({"actualOriginalNegativeSourceLeaf":evidence,"actualRootNegationMovedToEnclosingScope":true,"notNewAffirmativeWorldAssertion":true})})},
   Expr::All{children,source_operator}|Expr::Any{children,source_operator}=>{let mut rows=children.clone();rows[0]=affirmative_matrix(rows.first()?)?;Some(if matches!(expression,Expr::All{..}){Expr::All{children:rows,source_operator:source_operator.clone()}}else{Expr::Any{children:rows,source_operator:source_operator.clone()}})},
   _=>None
  }}
  if let Expr::All{children,source_operator}|Expr::Any{children,source_operator}=expression{
   if let Some(positive)=affirmative_matrix(expression){self.add_candidate(out,Expr::Not{child:Box::new(positive),source_operator:witness.clone()},resident)?;}
   if let Some(matrix)=children.first(){let mut alternatives=BTreeMap::new();let mut local=0u64;self.shared_negation_scopes(matrix,witness,&mut alternatives,&mut local)?;for (_,part) in alternatives{let mut rows=children.clone();rows[0]=part;let candidate=if matches!(expression,Expr::All{..}){Expr::All{children:rows,source_operator:source_operator.clone()}}else{Expr::Any{children:rows,source_operator:source_operator.clone()}};self.add_candidate(out,candidate,resident)?;}}
  }Ok(())
 }
 fn node(&self,token:u64)->Option<&Value>{self.graph["tokens"].as_array()?.iter().find(|n|id(n)==Some(token))}
 fn clause(&self,root:u64)->Option<&Value>{self.scope["clauses"].as_array()?.iter().find(|n|n["clauseTokenId"].as_u64()==Some(root))}
 fn leaf(&mut self,root:u64,ids:&BTreeSet<u64>)->Result<Vec<Expr>,String>{
  if ids.is_empty(){return Ok(vec![]);}self.charge(ids.len())?;
  let mut selected=ids.clone();let mut inherited=Value::Null;
  if self.clause(root).is_some_and(|r|r["hasIndependentSubject"]!=true){
   let mut parent=root;let mut visited=BTreeSet::new();
   loop{
    if !visited.insert(parent){break;}self.charge(1)?;
    let Some(edge)=self.scope["scopeEdges"].as_array().into_iter().flatten().find(|r|r["childClauseTokenId"].as_u64()==Some(parent)&&r["actualPredictedAttachment"]=="conj")else{break;};
    let Some(p)=edge["parentClauseTokenId"].as_u64()else{break;};let Some(clause)=self.clause(p)else{break;};
    let roles=clause["argumentRoleWitnesses"].as_array().into_iter().flatten().filter(|r|r["actualRoleHead"]["predictedDependencyRole"]=="nsubj"&&r["independentEmbeddedClause"]!=true).collect::<Vec<_>>();
    if let [r]=roles.as_slice(){let Some(subject)=r["actualRoleHead"]["tokenId"].as_u64()else{break;};
     let shared=r["sourceRoleScopeTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
     if shared.is_empty()||shared.iter().filter_map(|i|self.node(*i)).any(quantifier){break;}
     selected.extend(&shared);inherited=json!({"actualOriginalSubjectTokenId":subject,"actualOriginalSubjectRole":r,"originalCoordinationParentScope":p,"projectedChildScope":root,"sourceSubjectIdentityReusedNotInvented":true});break;
    }else if !roles.is_empty(){break;}parent=p;
   }
  }
  let mut graph=project(self.graph,root,&selected);if let Some(subject)=inherited["actualOriginalSubjectTokenId"].as_u64(){for n in graph["tokens"].as_array_mut().unwrap(){if id(n)==Some(subject){n["head"]=json!(root);}}}
  let nodes=graph["tokens"].as_array().unwrap();
  let projected_tokens=nodes.iter().filter_map(|n|{let a=n["byteSpan"][0].as_u64()?as usize;let b=n["byteSpan"][1].as_u64()?as usize;Some(json!({"tokenId":n["id"],"originalSpan":n["byteSpan"],"originalText":self.s.text.get(a..b)?}))}).collect::<Vec<_>>();
  // Quantifier and relative restrictions stay attached to their own leaf,
  // never turn into a literal nominal string or unbound variable.
  if nodes.iter().any(quantifier){
   let rows=if let Some(pack)=self.pack{foreign_roles::composed_quantifier_readings(self.s,pack,&graph,self.rank,self.memory,self.cancel)?}else{open_dialogue::composed_quantifier_readings(self.s,self.model,&graph,self.rank,self.memory,self.cancel)?};
   let source_surface=source_surface(self.graph,&self.s.text,ids);return Ok(rows.into_iter().map(|reading|Expr::Quantified{reading,source_surface:source_surface.clone()}).collect())
  }
  let rows=if let Some(pack)=self.pack{foreign_roles::embedded_query(self.s,&self.model.language,pack,&graph,self.rank)}else{open_dialogue::modal_content_candidates(self.s,self.model,&graph,self.rank,self.memory,true,self.cancel)?};
  // Complete finite role/modifier/negation scope must not be flattened
  // merely because the same source predicate has a binary grammar hit.
  let local_work=self.max_work.saturating_sub(self.work)as u64;
  let scoped=if local_work>0{match super::scoped_predication::composed_leaf(self.s,self.model,self.pack,&graph,self.rank,local_work,self.memory,rows.is_empty(),self.cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Err("E_SCOPE_COMPOSITION_BOUND".into()),Err(e)=>return Err(e)}}else{vec![]};
  let mut scoped_out=BTreeMap::<String,Expr>::new();
  for mut row in scoped{let Ok(atoms)=decode::<Vec<Atom>>(&row["meaning"]["atoms"],"complete projected scoped predicate leaf")else{continue;};let [atom]=atoms.as_slice()else{continue;};if atom.predicate!="source_scoped_predication"||atom.validate(true).is_err(){continue;}
   self.charge(nodes.len())?;if inherited.is_object(){row["actualInheritedSourceSubject"]=inherited.clone();}
   row["actualProjectedSourceTokenWitnesses"]=json!(projected_tokens);row["actualProjectedSourceClauseRoot"]=json!(root);
   row["actualOriginalScopedClauseSurface"]=json!(source_surface(self.graph,&self.s.text,&selected));row["actualOriginalScopedClauseLanguage"]=json!(self.model.language);
   scoped_out.entry(super::scoped_predication::scoped_atom_neutral_key(atom)).or_insert(Expr::Ground{atoms,evidence:row});
  }
  let original_open_role=rows.iter().any(|r|decode::<Vec<Atom>>(&r["meaning"]["atoms"],"original projected query roles").ok().is_some_and(|atoms|atoms.iter().flat_map(|a|a.arguments.iter()).any(|v|!semantic::variables(v).is_empty())));
  if !scoped_out.is_empty()&&!original_open_role{return Ok(scoped_out.into_values().collect());}
  let mut out=scoped_out.into_values().collect::<Vec<_>>();let mut seen=BTreeSet::new();
  for mut row in rows{
   let m=&row["meaning"];let Some(act)=m["act"].as_str().filter(|v|matches!(*v,"query"|"count-query"))else{continue;};if m["sourceTypedAnswerConstraint"].is_object()||m["sourceTypedAnswerConstraints"].is_array()||m["supersedesFact"].is_string()||row["unresolvedReference"].is_object()||row["unresolvedReferences"].as_array().is_some_and(|v|!v.is_empty())||row["sourceEvidence"]["sourceAdditiveFocusAmbiguous"]==true||!referent_context::correction_references_live(self.s,m)||m["openEventFrame"].is_object(){continue;}
   let Ok(atoms)=decode::<Vec<Atom>>(&m["atoms"],"scoped native original relation")else{continue;};
   if atoms.is_empty()||atoms.iter().any(|a|a.validate(false).is_err()||a.predicate.starts_with("event_")){continue;}
   let has_variables=atoms.iter().flat_map(|a|a.arguments.iter()).any(|v|!semantic::variables(v).is_empty());
   if has_variables{
    // The acquired projected source decoder has admitted the entire
    // role arrangement. An open role must also correspond to an actual
    // interrogative grammatical token in this source clause, rather than
    // a variable introduced by forcing question mode on a guard.
    let source_interrogative=nodes.iter().any(|n|n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")||t.contains("PronType=Rel"))&&matches!(n["partOfSpeech"].as_str(),Some("PRON"|"DET"|"ADV"))||self.pack.is_some_and(|p|n["surface"].as_str().is_some_and(|w|p.surface["interrogativeForms"].get(&w.to_lowercase()).is_some())));
    if !source_interrogative||super::super::query::validate_exclusion(&atoms,m.get("excludedBinding").filter(|v|!v.is_null())).is_err(){continue;}
    let act=act.to_owned();let excluded=m["excludedBinding"].clone();let key=json!(["binding-query",atoms,act,excluded]).to_string();
    if seen.insert(key){if inherited.is_object(){row["actualInheritedSourceSubject"]=inherited.clone();}row["actualProjectedSourceTokenWitnesses"]=json!(projected_tokens);row["actualProjectedSourceClauseRoot"]=json!(root);row["actualOriginalSourceObligationContract"]=control_language_structure::objective::source_contract_from_graph(self.model,&self.s.text,self.graph,&Value::Null).unwrap_or(Value::Null);out.push(Expr::BindingQuery{atoms,act,excluded,evidence:row,source_surface:source_surface(self.graph,&self.s.text,&selected)});}continue;
   }
   if act!="query"||!m["excludedBinding"].is_null()||atoms.iter().any(|a|a.validate(true).is_err()){continue;}
   if seen.insert(json!(&atoms).to_string()){if inherited.is_object(){row["actualInheritedSourceSubject"]=inherited.clone();}row["actualProjectedSourceTokenWitnesses"]=json!(projected_tokens);row["actualProjectedSourceClauseRoot"]=json!(root);out.push(Expr::Ground{atoms,evidence:row});}
  }
  Ok(out)
 }
 fn scope(&mut self,root:u64,depth:usize,skip:&BTreeSet<u64>)->Result<Vec<Expr>,String>{
  self.charge(1)?;if !self.active.insert(root){return Ok(vec![]);}
  let Some(clause)=self.clause(root).cloned()else{return Ok(vec![]);};
  let mut ids=clause["ownedSourceTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
  let mut edges=self.scope["scopeEdges"].as_array().into_iter().flatten().filter(|e|e["parentClauseTokenId"].as_u64()==Some(root)).cloned().collect::<Vec<_>>();
  edges.sort_by_key(|e|e["originalEmbeddedClausePredicate"]["originalSpan"][0].as_u64().unwrap_or(0));
  // Relative or clausal argument content belongs to the leaf's own scope,
  // not a new factual conjunct. Keep exact descendant token ownership.
  let embedded=edges.iter().filter(|e|matches!(e["actualPredictedAttachment"].as_str(),Some("acl:relcl"|"acl"|"ccomp"|"xcomp"))).filter_map(|e|e["childClauseTokenId"].as_u64()).collect::<BTreeSet<_>>();
  let mut embedded_all=embedded.clone();
  loop{self.charge(1)?;let old=embedded_all.clone();for e in self.scope["scopeEdges"].as_array().into_iter().flatten(){if e["parentClauseTokenId"].as_u64().is_some_and(|v|old.contains(&v)){if let Some(v)=e["childClauseTokenId"].as_u64(){embedded_all.insert(v);}}}if old==embedded_all{break;}}
  for child in embedded_all{if let Some(c)=self.clause(child){ids.extend(c["ownedSourceTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64));}}
  edges.retain(|e|e["childClauseTokenId"].as_u64().is_none_or(|v|!embedded.contains(&v)));
  if !skip.is_subset(&ids){return Ok(vec![]);}ids.retain(|i|!skip.contains(i));
  for token in ids.iter().chain(skip.iter()){if !self.used.insert(*token){return Ok(vec![]);}}
  let event_edges=edges.iter().filter(|e|e["actualPredictedAttachment"]=="advcl"&&e["originalOperatorMarkers"].as_array().is_some_and(|m|m.iter().any(|r|r["candidateOperatorMeanings"].as_array().is_some_and(|v|v.iter().any(|x|matches!(x.as_str(),Some("main-before-subordinate"|"subordinate-before-main"|"temporal-overlap"|"temporal-association"|"subordinate-reported-explanation"|"reported-contrast"))))))).cloned().collect::<Vec<_>>();
  let event_edge=if self.model.language=="en"&&event_edges.len()==1{let e=&event_edges[0];let child=e["childClauseTokenId"].as_u64();let exact=e["originalOperatorMarkers"].as_array().is_some_and(|m|m.len()==1&&m[0]["candidateOperatorMeanings"].as_array().is_some_and(|v|v.len()==1)&&m[0]["originalMarkerModifiers"].as_array().is_some_and(|v|v.is_empty()));
   let terminal=child.is_some_and(|id|!self.scope["scopeEdges"].as_array().into_iter().flatten().any(|e|e["parentClauseTokenId"].as_u64()==Some(id)));
   let negative=ids.iter().copied().chain(child.and_then(|id|self.clause(id)).into_iter().flat_map(|c|c["ownedSourceTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64))).filter_map(|i|self.node(i)).any(|n|n["tag"].as_str().is_some_and(|t|t.contains("Polarity=Neg"))||n["surface"].as_str().is_some_and(|v|matches!(v.to_ascii_lowercase().as_str(),"not"|"n't"|"never")));
   if exact&&terminal&&!negative{Some(e.clone())}else{None}
  }else{None};
  let mut readings=if let Some(edge)=event_edge.as_ref(){let Some(child)=edge["childClauseTokenId"].as_u64()else{return Ok(vec![]);};
   if self.scope["scopeEdges"].as_array().into_iter().flatten().any(|e|e["parentClauseTokenId"].as_u64()==Some(child)){return Ok(vec![]);}
   let Some(c)=self.clause(child)else{return Ok(vec![]);};let child_ids=c["ownedSourceTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
   let markers=edge["originalOperatorMarkers"].as_array().map(Vec::as_slice).unwrap_or(&[]);let [marker]=markers else{return Ok(vec![]);};
   // A temporal/conditional ambiguity cannot be resolved by discarding
   // the conditional reading merely because event identity is known.
   if marker["candidateOperatorMeanings"].as_array().is_none_or(|m|m.len()!=1){return Ok(vec![]);}
   if ids.iter().chain(child_ids.iter()).filter_map(|i|self.node(*i)).any(|n|n["tag"].as_str().is_some_and(|t|t.contains("Polarity=Neg"))||n["surface"].as_str().is_some_and(|v|matches!(v.to_ascii_lowercase().as_str(),"not"|"n't"|"never"))){return Ok(vec![]);}
   for token in &child_ids{if !self.used.insert(*token){return Ok(vec![]);}}
   let complete=ids.union(&child_ids).copied().collect::<BTreeSet<_>>();let projected=project(self.graph,root,&complete);
   let rows=event_reasoning::composed_query_readings(self.s,self.model,&projected,self.rank,self.memory,self.cancel)?;
   let source_surface=source_surface(self.graph,&self.s.text,&complete);edges.retain(|e|e!=edge);
   rows.into_iter().filter_map(|r|{let atoms=decode::<Vec<Atom>>(&r["actualEventRelationAtoms"],"composed event relation atoms").ok()?;Some(Expr::Event{atoms,evidence:r,source_surface:source_surface.clone()})}).collect()
  }else{self.leaf(root,&ids)?};if readings.is_empty(){return Ok(vec![]);}
  let mut coords=vec![];let mut guards=vec![];
  for edge in edges{
   let Some(child)=edge["childClauseTokenId"].as_u64()else{return Ok(vec![]);};
   let markers=edge["originalOperatorMarkers"].as_array().map(Vec::as_slice).unwrap_or(&[]);
   let Some((skip,operator_evidence))=self.marker_scope(child,markers)?else{return Ok(vec![]);};
   let simple=markers.len()==1&&markers[0]["originalMarkerModifiers"].as_array().is_some_and(|m|m.is_empty())&&skip.len()==1;
   let kind=if simple{let marker=&markers[0];let node=marker["originalMarker"]["tokenId"].as_u64().and_then(|i|self.node(i));match edge["actualPredictedAttachment"].as_str(){
    Some("conj")=>node.and_then(|n|original_operator(&self.model.language,n)),
    Some("advcl")=>match marker["candidateOperatorMeanings"].as_array().map(Vec::as_slice){Some([v])if v=="conditional-trigger"=>Some("given"),Some([v])if v=="exception-condition"=>Some("unless"),_=>None},_=>None
   }}else{None};
   let child_rows=self.scope(child,depth+1,&skip)?;if child_rows.is_empty(){return Ok(vec![]);}
   let mut edge=edge;edge["actualCompleteOperatorTokenScope"]=operator_evidence;
   match kind{Some("given"|"unless")=>guards.push((kind.unwrap(),edge,child_rows)),Some("all"|"any")=>coords.push((kind.unwrap(),edge,child_rows)),_=>coords.push(("unresolved",edge,child_rows))}

  }
  // Every original operator is preserved; exact competing associations
  // are derived across arbitrary-length source sequences under the grant.
  let shared_negation=if !coords.is_empty()&&coords.iter().all(|(kind,e,_)|matches!(*kind,"all"|"any")&&e["possibleSharedScopeAcrossCoordination"]==true&&e["childClauseTokenId"].as_u64().and_then(|i|self.clause(i)).is_some_and(|c|c["hasIndependentSubject"]!=true)){
   let operators=clause["localOperatorWitnesses"].as_array().into_iter().flatten().filter(|o|o["scopeKindCandidate"]=="predicate-or-auxiliary"&&o["candidateOperatorFamilies"].as_array().is_some_and(|v|v.iter().any(|r|r=="negative-polarity"))).cloned().collect::<Vec<_>>();
   (!operators.is_empty()).then(||json!({"actualOriginalSharedMatrixNegativeOperatorWitnesses":operators,"actualOriginalScopeClause":root,"actualSharedSubjectCoordinationEdges":coords.iter().map(|(_,e,_)|e).collect::<Vec<_>>(),"actualAlternativeWholeOrLocalPolarityScope":true,"notCrossClauseFactualNegationPropagation":true}))
  }else{None};
  readings=self.coordinate(readings,coords)?;
  if let Some(witness)=shared_negation{let mut alternatives=BTreeMap::new();let mut resident=0u64;for expression in readings{self.add_candidate(&mut alternatives,expression.clone(),&mut resident)?;self.shared_negation_scopes(&expression,&witness,&mut alternatives,&mut resident)?;}readings=alternatives.into_values().collect();}
  for(kind,e,rows)in guards{let mut next=BTreeMap::new();let mut resident=0;
   for a in &readings{for b in &rows{
    let guard=if kind=="unless"{Expr::Not{child:Box::new(b.clone()),source_operator:e.clone()}}else{b.clone()};
    self.guard_scopes(a,&guard,&e,&mut next,&mut resident)?;
   }}readings=next.into_values().collect();
  }
  self.active.remove(&root);Ok(readings)
 }
}
fn combine(op:&str,a:Expr,b:Expr,source_operator:Value)->Expr{
 match op{"all"=>Expr::All{children:vec![a,b],source_operator},"any"=>Expr::Any{children:vec![a,b],source_operator},_=>Expr::Unresolved{children:vec![a,b],source_operator}}
}
#[derive(Clone,Copy,Default)]
struct Support{yes:bool,no:bool}
impl Support{
 fn status(self)->&'static str{match(self.yes,self.no){(true,true)=>"inconsistent",(true,false)=>"supported",(false,true)=>"refuted",_=>"unknown"}}
 fn from_status(v:&Value)->Self{match v.as_str(){Some("supported")=>Self{yes:true,no:false},Some("refuted")=>Self{yes:false,no:true},Some("inconsistent")=>Self{yes:true,no:true},_=>Self::default()}}
 fn invert(self)->Self{Self{yes:self.no,no:self.yes}}
}
fn aggregate(values:&[Support],all:bool)->Support{if values.is_empty(){return Support::default();}if all{Support{yes:values.iter().all(|v|v.yes),no:values.iter().any(|v|v.no)}}else{Support{yes:values.iter().any(|v|v.yes),no:values.iter().all(|v|v.no)}}}
/// Guard normalization preserves explicit negation and alternatives; no
/// material implication, no negation-as-failure and no domain closure.
fn guard_branches(expr:&Expr,negate:bool,work:&mut u64,memory:u64)->Result<Option<Vec<Vec<Atom>>>,String>{
 if *work==0{return Err("E_RESOURCE: exact guard branch normalization work".into());}*work-=1;
 Ok(match expr{
  Expr::Ground{atoms,..}=>if negate{Some(atoms.iter().map(|a|vec![a.opposite()]).collect())}else{Some(vec![atoms.clone()])},
  Expr::Not{child,..}=>guard_branches(child,!negate,work,memory)?,
  Expr::All{children,..}|Expr::Any{children,..}=>{
   let all=matches!(expr,Expr::All{..})!=negate;let mut result=if all{vec![vec![]]}else{vec![]};
   for child in children{let Some(next)=guard_branches(child,negate,work,memory)?else{return Ok(None);};let mut joined=BTreeMap::<String,Vec<Atom>>::new();let mut bytes=0u64;
    let mut add=|mut v:Vec<Atom>|->Result<(),String>{if *work==0{return Err("E_RESOURCE: exact guard branch expansion work".into());}*work-=1;v.sort_by_key(Atom::key);v.dedup();let key=json!(v).to_string();if !joined.contains_key(&key){bytes=bytes.saturating_add((key.len()as u64).saturating_mul(16));if bytes>memory{return Err("E_RESOURCE: exact guard branch expansion memory".into());}joined.insert(key,v);}Ok(())};
    if all{for a in &result{for b in &next{let mut v=a.clone();v.extend(b.clone());add(v)?;}}}else{for v in result.into_iter().chain(next){add(v)?;}}result=joined.into_values().collect();
   }Some(result)
  }
  _=>None,
 })
}
struct Context{assumptions:Vec<Atom>,proof:Value}
fn contains_scoped(expr:&Expr)->bool{match expr{
 Expr::Ground{atoms,..}|Expr::Event{atoms,..}=>atoms.iter().any(|a|a.predicate=="source_scoped_predication"),
 Expr::All{children,..}|Expr::Any{children,..}=>children.iter().any(contains_scoped),
 Expr::Unresolved{..}|Expr::BindingQuery{..}=>true,Expr::Given{guard,then,..}=>contains_scoped(guard)||contains_scoped(then),Expr::Not{child,..}=>contains_scoped(child),_=>false
}}
fn exact_assumption_conflict(assumptions:&[Atom])->bool{
 let keys=assumptions.iter().map(|a|if a.predicate=="source_scoped_predication"{super::scoped_predication::scoped_atom_neutral_key(a)}else{a.key()}).collect::<BTreeSet<_>>();
 assumptions.iter().any(|a|{let opposite=a.opposite();if a.predicate=="source_scoped_predication"{keys.contains(&super::scoped_predication::scoped_atom_neutral_key(&opposite))}else{keys.contains(&opposite.key())}})
}
fn direct_targets(expr:&Expr,out:&mut BTreeMap<String,Atom>){match expr{Expr::Ground{atoms,..}|Expr::Event{atoms,..}=>for atom in atoms{out.entry(atom.key()).or_insert_with(||atom.clone());},Expr::All{children,..}|Expr::Any{children,..}=>for child in children{direct_targets(child,out);},Expr::Not{child,..}=>direct_targets(child,out),Expr::Given{..}|Expr::Quantified{..}|Expr::BindingQuery{..}|Expr::Unresolved{..}=>{}}}
struct Evaluator<'a>{s:&'a Interaction,grant:&'a Value,cancel:&'a AtomicBool,work:u64,max:u64,memo:&'a mut BTreeMap<String,Value>,resident:u64,blocker:Value}
impl Evaluator<'_>{
 fn charge(&mut self,n:u64)->Result<bool,String>{if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: composed source scope".into());}if self.work.saturating_add(n)>self.max{return Ok(false);}self.work=self.work.saturating_add(n);Ok(true)}
 fn memo_key(&self,kind:&str,input:&Value)->Result<String,String>{digest("control.composed-source-context-memo",&json!([kind,self.s.source,self.s.source_text_origin_offset,self.s.knowledge.revision,self.s.time,super::super::meaning_context::project_identity(self.s),input]))}
 fn local_grant(&self,key:&str)->Result<Value,String>{let mut grant=self.grant.clone();grant["work"]=json!(self.max.saturating_sub(self.work));let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let held=crate::cognition::workspace::serialized_extent(self.memo)?.saturating_mul(8).saturating_sub(self.memo.get(key).map(|v|crate::cognition::workspace::serialized_extent(v)).transpose()?.unwrap_or(0).saturating_mul(8));grant["memoryBytes"]=json!(memory.saturating_sub(self.resident.saturating_add(held)).max(1));Ok(grant)}
 fn ground_branch(&mut self,assumptions:&[Atom],targets:&[Atom])->Result<Option<Value>,String>{let key=self.memo_key("source-native-ground-context",&json!([assumptions,targets]))?;if let Some(row)=self.memo.get(&key).filter(|r|r["complete"]==true){return Ok(Some(row["proof"].clone()));}
  let budget=self.max.saturating_sub(self.work);if budget==0{return Ok(None);}let grant=self.local_grant(&key)?;let checkpoint=self.memo.get(&key).and_then(|r|r.get("checkpoint")).filter(|v|v.is_object());let proof=match contextual_quantifier::advance_ground(self.s,targets,assumptions,checkpoint,&grant,self.cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{self.blocker=json!({"kind":"renewable-work-grant","detail":e,"minimumWork":budget.saturating_mul(2),"actualExactOriginalConditionalSourceRuleAdmissionPending":true});return Ok(None);},Err(e)=>return Err(e)};self.work=self.work.saturating_add(proof["progress"]["workThisGrant"].as_u64().unwrap_or(0).max(1).min(budget));
  if proof["complete"]!=true{let checkpoint=proof["checkpoint"].clone();let mut blocker=proof["blocker"].clone();if blocker.is_null(){blocker=json!({"kind":"renewable-work-grant"});}if let Some(bytes)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(bytes.saturating_add(self.resident));}self.blocker=blocker.clone();self.memo.insert(key,json!({"complete":false,"checkpoint":checkpoint,"blocker":blocker,"actualOriginalAssumptions":assumptions,"actualDirectTargets":targets}));return Ok(None);}
  self.memo.insert(key,json!({"complete":true,"proof":proof}));Ok(Some(proof))
 }
 fn context(&mut self,mut assumptions:Vec<Atom>,then:&Expr)->Result<Option<Context>,String>{
  assumptions.sort_by_key(Atom::key);assumptions.dedup();if exact_assumption_conflict(&assumptions){return Ok(None);}
  let mut target_map=BTreeMap::new();direct_targets(then,&mut target_map);let targets=target_map.into_values().filter(|a|a.predicate!="source_scoped_predication"||self.s.knowledge.rules.iter().any(|r|r.conclusion.predicate==a.predicate)||source_rules::relevant_for(self.s,a)).collect::<Vec<_>>();if targets.is_empty(){return Ok(Some(Context{assumptions,proof:json!({"directGroundConsequencesNotRequested":true,"actualNestedQuantifiedContextsEvaluatedIndependently":true,"worldFactsAsserted":false})}));}
  let Some(proof)=self.ground_branch(&assumptions,&targets)?else{return Ok(None);};Ok(Some(Context{assumptions,proof}))
 }
 fn binding_query(&mut self,atoms:&[Atom],act:&str,excluded:&Value,ctx:Option<&Context>)->Result<(Support,Value),String>{
  let assumptions=ctx.map(|c|c.assumptions.as_slice()).unwrap_or(&[]);
  let key=self.memo_key("native-composed-binding-query",&json!([atoms,act,excluded,assumptions]))?;
  if let Some(row)=self.memo.get(&key).filter(|r|r["complete"]==true){let p=row["proof"].clone();return Ok((Support::from_status(&p["status"]),p));}
  let budget=self.max.saturating_sub(self.work);if budget==0{return Ok((Support::default(),json!({"kind":"binding-query","status":"unknown","boundedIncomplete":true})));}
  let grant=self.local_grant(&key)?;let checkpoint=self.memo.get(&key).and_then(|r|r.get("checkpoint")).filter(|v|v.is_object());
  let result=match contextual_quantifier::advance_query_world(self.s,atoms,act,(!excluded.is_null()).then_some(excluded),assumptions,checkpoint,&grant,self.cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{self.blocker=json!({"kind":"renewable-work-grant","detail":e,"minimumWork":budget.saturating_mul(2),"actualOriginalBindingQuerySourceRetained":true});return Ok((Support::default(),json!({"kind":"binding-query","status":"unknown","boundedIncomplete":true})));},Err(e)=>return Err(e)};
  self.work=self.work.saturating_add(result["progress"]["workThisGrant"].as_u64().unwrap_or(0).max(1).min(budget));
  if result["complete"]!=true{let mut blocker=result["blocker"].clone();if blocker.is_null(){blocker=json!({"kind":"renewable-work-grant"});}if let Some(bytes)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(bytes.saturating_add(self.resident));}self.blocker=blocker.clone();self.memo.insert(key,json!({"complete":false,"checkpoint":result["checkpoint"],"blocker":blocker}));return Ok((Support::default(),json!({"kind":"binding-query","status":"unknown","boundedIncomplete":true,"actualOriginalBindingQueryFrontierRetained":true})));}
  let answer=&result["answer"];let completed=answer["closureComplete"]==true;
  let status=if completed{Support::from_status(&answer["status"])}else{Support::default()};
  let proof=json!({"kind":"binding-query","status":status.status(),"actualOriginalAnswerQuery":{"act":act,"atoms":atoms,"excludedBinding":excluded},"actualNativeJoinedAnswer":answer,"actualOriginalAssumptions":assumptions,"actualExactEvaluatedScopeClosureComplete":completed,"actualProjectionNotFactualConjunct":true,"hypotheticalOnly":ctx.is_some(),"worldFactsAsserted":false,"externalEffectsAuthorized":false});self.memo.insert(key,json!({"complete":true,"proof":proof}));Ok((status,proof))
 }
 fn quantify(&mut self,reading:&Value,ctx:Option<&Context>)->Result<(Support,Value),String>{let assumptions=ctx.map(|c|c.assumptions.as_slice()).unwrap_or(&[]);let mut demands=decode::<Vec<Atom>>(&reading["premises"],"original scoped quantifier dependencies")?;demands.push(decode::<Atom>(&reading["conclusion"],"original scoped quantified conclusion")?);let isolated=ctx.is_some()||!self.s.knowledge.query_complete(&demands)||contextual_quantifier::relevant(self.s,&json!([reading]));let key=self.memo_key(if ctx.is_some(){"hypothetical-quantified"}else if isolated{"factual-source-closure-quantified"}else{"factual-quantified"},&json!([reading,assumptions]))?;if let Some(row)=self.memo.get(&key).filter(|r|r["complete"]==true){let proof=row["proof"].clone();return Ok((Support::from_status(&proof["status"]),proof));}
  let budget=self.max.saturating_sub(self.work);if budget==0{return Ok((Support::default(),json!({"kind":"quantified","status":"unknown","boundedIncomplete":true})));}let grant=self.local_grant(&key)?;let checkpoint=self.memo.get(&key).and_then(|r|r.get("checkpoint")).filter(|v|v.is_object());let result=if isolated{contextual_quantifier::advance(self.s,reading,assumptions,checkpoint,&grant,self.cancel)?}else{open_dialogue::evaluate_quantified_scopes(&self.s.knowledge,&json!([reading]),self.s.time,checkpoint,&grant,self.cancel)?};let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);self.work=self.work.saturating_add(used.max(1).min(budget));
  if result["complete"]!=true&&result["state"]=="blocked"&&!result["checkpoint"].is_object(){let proof=json!({"kind":"quantified","status":"unknown","actualNativeQuantifiedSourceProofBlocked":result,"boundedIncomplete":false,"worldFactsAsserted":false});self.memo.insert(key,json!({"complete":true,"proof":proof}));return Ok((Support::default(),proof));}
  if result["complete"]!=true{let mut blocker=result["blocker"].clone();if let Some(bytes)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(bytes.saturating_add(self.resident));}self.blocker=if blocker.is_null(){json!({"kind":"renewable-work-grant"})}else{blocker.clone()};self.memo.insert(key,json!({"complete":false,"checkpoint":result["checkpoint"],"blocker":blocker,"actualOriginalQuantifiedReading":reading,"actualOriginalAssumptions":assumptions}));return Ok((Support::default(),json!({"kind":"quantified","status":"unknown","boundedIncomplete":true,"actualNativeQuantifiedCursorRetained":true,"actualHypotheticalScope":ctx.is_some(),"actualCurrentProgress":result["progress"]})));}
  let value=Support::from_status(&result["status"]);let proof=json!({"kind":"quantified","status":value.status(),"actualScopedQuantifierProof":if isolated{result["actualScopedQuantifierProof"].clone()}else{result.clone()},"actualIsolatedConditionalQuantifierProof":if ctx.is_some(){result.clone()}else{Value::Null},"actualFactualSourceScopedNativeClosure":if isolated&&ctx.is_none(){result}else{Value::Null},"hypotheticalOnly":ctx.is_some(),"boundedIncomplete":false,"worldFactsAsserted":false});self.memo.insert(key,json!({"complete":true,"proof":proof}));Ok((value,proof))
 }
 fn scoped_atom(&mut self,a:&Atom,ctx:Option<&Context>)->Result<(Support,Value),String>{
  let assumptions=ctx.map(|c|c.assumptions.as_slice()).unwrap_or(&[]);let extra:Vec<Value>=vec![];
  let key=self.memo_key("native-scoped-role-composition",&json!([a,assumptions,extra]))?;
  if let Some(row)=self.memo.get(&key).filter(|r|r["complete"]==true){let p=row["proof"].clone();return Ok((Support::from_status(&p["status"]),p));}
  let base_key=self.memo_key("native-scoped-role-composition-base",&json!([a,assumptions,extra]))?;
  let mut proof=if let Some(row)=self.memo.get(&base_key).filter(|r|r["complete"]==true){row["proof"].clone()}else{
   let budget=self.max.saturating_sub(self.work);if budget==0{return Ok((Support::default(),json!({"atom":a,"status":"unknown","boundedIncomplete":true})));}let grant=self.local_grant(&base_key)?;
   let cursor=self.memo.get(&base_key).and_then(|row|row.get("checkpoint")).filter(|v|v.is_object());
   let result=super::scoped_predication::evaluation::branch::advance(self.s,a,assumptions,&extra,cursor,&grant,self.cancel)?;
   self.work=self.work.saturating_add(result["progress"]["workThisGrant"].as_u64().unwrap_or(0).min(budget));
   if result["complete"]!=true{let mut blocker=result["blocker"].clone();if let Some(bytes)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(bytes.saturating_add(self.resident));}self.blocker=if blocker.is_null(){json!({"kind":"renewable-work-grant"})}else{blocker.clone()};self.memo.insert(base_key,json!({"complete":false,"checkpoint":result["checkpoint"],"blocker":blocker}));return Ok((Support::default(),json!({"atom":a,"status":"unknown","boundedIncomplete":true,"actualOriginalScopedRoleFrontierRetained":true}))); }
   let p=result["actualScopedBranchProof"].clone();self.memo.insert(base_key,json!({"complete":true,"proof":p}));p
  };let mut support=Support::from_status(&proof["status"]);
  if proof["actualIncompatibleOriginalSemanticAssumptions"].as_array().is_some_and(|rows|!rows.is_empty()){
   // The locally projected source assumptions conflict. Do not recover
   // apparent support from an independently scheduled exact rule path
   // that did not have this semantic conflict in its source boundary.
   self.memo.insert(key,json!({"complete":true,"proof":proof.clone()}));return Ok((Support::default(),proof));
  }
  // An independently proven exact native rule conclusion can coexist
  // with operand entailment. It is not substituted for an unknown role.
  let exact=if source_rules::normalize(a).is_none(){None}else if let Some(ctx)=ctx{ctx.proof["actualScopedGroundProofs"].as_array().into_iter().flatten().find(|r|r["actualOriginalGroundTarget"]==json!(a)&&r["actualIsolatedSourceProof"]["closureComplete"]==true).map(|r|json!({"status":r["actualScopedBranchStatus"],"proof":r}))}else if source_rules::relevant_for(self.s,a){let Some(branch)=self.ground_branch(&[],std::slice::from_ref(a))?else{return Ok((Support::default(),json!({"atom":a,"status":"unknown","boundedIncomplete":true,"actualOriginalConditionalRuleClosurePending":true})));};branch["actualScopedGroundProofs"].as_array().and_then(|v|v.first()).map(|r|json!({"status":r["actualScopedBranchStatus"],"proof":r}))}else{let r=self.s.knowledge.query(a,self.s.time)?;(r["closureComplete"]==true).then_some(json!({"status":r["status"],"proof":r}))};
  if let Some(exact)=exact{
   let compatible=ctx.is_none()||proof["actualWithheldQualifiedEquivalentOppositeSourceFacts"].as_object().is_none_or(|rows|rows.keys().all(|id|ctx.is_some_and(|c|c.proof["actualWithheldQualifiedEquivalentOppositeSourceFacts"].get(id).is_some())));
   if !compatible{
    // Ground and scoped paths must agree that exact learned opposite
    // source dependencies have been withheld before merging truth.
    proof["actualExactNativeRuleProofAwaitingCounterfactualSourceCompatibility"]=exact;
   }else{let v=Support::from_status(&exact["status"]);support.yes|=v.yes;support.no|=v.no;proof["actualIndependentExactNativeRuleProof"]=exact;}
  }
  if let Some(context)=ctx{
   let normalized=source_rules::normalized_or_original(a);let keys=&context.proof["actualOriginalScopedConflictAtomKeys"];
   if keys.as_array().is_some_and(|rows|rows.iter().any(|r|r==&json!(normalized.key())||r==&json!(normalized.opposite().key()))){
    // Unlike an ordinary lack of evidence, this source proposition has
    // an explicitly incompatible derived counterpart in the same local
    // semantic world. A direct assumption receipt or scoped atom match
    // must not conceal that contradictory rule consequence.
    support=Support::default();proof["actualCounterfactualSemanticConflictRequiresResolution"]=json!(true);proof["actualCounterfactualDerivedConflictReceipts"]=context.proof["actualDerivedSemanticAssumptionContradictions"].clone();
   }
  }
  proof["status"]=json!(support.status());proof["actualExactEvaluatedScopeClosureComplete"]=json!(true);proof["hypotheticalOnly"]=json!(ctx.is_some());self.memo.insert(key,json!({"complete":true,"proof":proof}));Ok((support,proof))
 }
 fn atom(&mut self,a:&Atom,ctx:Option<&Context>)->Result<(Support,Value),String>{
  if a.predicate=="source_scoped_predication"{return self.scoped_atom(a,ctx);}
  let observed=self.s.knowledge.query(a,self.s.time)?;let mut support=Support::from_status(&observed["status"]);let mut assumed=Value::Null;let mut isolated=Value::Null;let mut complete=observed["closureComplete"]==true;
  if let Some(ctx)=ctx{if ctx.assumptions.contains(a){assumed=json!(a);}else if ctx.assumptions.contains(&a.opposite()){assumed=json!(a.opposite());}
   if let Some(row)=ctx.proof["actualScopedGroundProofs"].as_array().into_iter().flatten().find(|r|r["actualOriginalGroundTarget"]==json!(a)){isolated=row.clone();support=Support::from_status(&row["actualScopedBranchStatus"]);complete=row["actualIsolatedSourceProof"]["closureComplete"]==true;}
   else{support=Support::default();complete=false;}
  }else if !complete||source_rules::relevant_for(self.s,a){if let Some(branch)=self.ground_branch(&[],std::slice::from_ref(a))?{if let Some(row)=branch["actualScopedGroundProofs"].as_array().and_then(|r|r.first()){isolated=json!({"actualExactNativeSourceBranch":branch,"actualIsolatedSourceProof":row["actualIsolatedSourceProof"]});support=Support::from_status(&row["actualScopedBranchStatus"]);complete=row["actualIsolatedSourceProof"]["closureComplete"]==true;}else{support=Support::default();}}
   else{return Ok((Support::default(),json!({"atom":a,"status":"unknown","actualCurrentProof":observed,"boundedIncomplete":true,"actualDirectSourceProofCursorRetained":true})));}}
  Ok((support,json!({"atom":a,"status":support.status(),"actualCurrentProof":observed,"exactIsolatedAssumption":assumed,"actualIsolatedSourceScopedNativeProof":isolated,"actualExactEvaluatedScopeClosureComplete":complete,"actualHypotheticalDerivation":if ctx.is_some(){json!([isolated])}else{json!([])},"hypotheticalNotObserved":ctx.is_some(),"worldFactsAsserted":false})))
 }
 fn eval(&mut self,expr:&Expr,ctx:Option<&Context>,depth:usize)->Result<(Support,Value),String>{
  if !self.charge(1)?{return Ok((Support::default(),json!({"status":"unknown","boundedIncomplete":true})));}let result=match expr{
   Expr::Ground{atoms,..}=>{let mut states=vec![];let mut rows=vec![];for a in atoms{if !self.charge(1)?{states.push(Support::default());rows.push(json!({"atom":a,"boundedIncomplete":true}));continue;}let(v,r)=self.atom(a,ctx)?;states.push(v);rows.push(r);}let v=aggregate(&states,true);(v,json!({"kind":"ground","status":v.status(),"proofs":rows}))}
   Expr::BindingQuery{atoms,act,excluded,..}=>self.binding_query(atoms,act,excluded,ctx)?,
   Expr::Quantified{reading,..}=>self.quantify(reading,ctx)?,
   Expr::Event{atoms,evidence,..}=>{
    if atoms.is_empty(){(Support::default(),json!({"kind":"event","status":"unknown","actualOriginalEventScope":evidence,"eventOccurrenceOrHypotheticalRelationNotEstablished":true}))}
    else{let mut reports=vec![];let mut values=vec![];for a in atoms{if !self.charge(1)?{values.push(Support::default());reports.push(json!({"boundedIncomplete":true}));continue;}if ctx.is_some(){let(v,r)=self.atom(a,ctx)?;values.push(v);reports.push(r);}else{let r=event_reasoning::composed_relation_proof(self.s,a,self.cancel)?;values.push(Support::from_status(&r["status"]));reports.push(r);}}let v=aggregate(&values,true);(v,json!({"kind":"event","status":v.status(),"actualRelationProofs":reports,"actualOriginalEventScope":evidence,"hypotheticalOnly":ctx.is_some(),"eventOccurrenceNotAsserted":ctx.is_some(),"causalIdentificationEstablished":false}))}
   }
   Expr::All{children,..}|Expr::Any{children,..}=>{let all=matches!(expr,Expr::All{..});let mut values=vec![];let mut proof=vec![];for child in children{let(v,r)=self.eval(child,ctx,depth+1)?;values.push(v);proof.push(r);}let v=aggregate(&values,all);(v,json!({"kind":if all{"all"}else{"any"},"status":v.status(),"children":proof,"noCrossClauseBindingAssumed":true}))}
   Expr::Unresolved{children,source_operator}=>{
    // Exact independently parsed operands are retained, but their
    // dependency is unresolved. Do not query or assert a child as a
    // factual conjunct when it could be a condition or exception.
    (Support::default(),json!({"kind":"unresolved","status":"unknown","actualOriginalOperatorMeaningUnresolved":true,"actualOriginalOperatorScope":source_operator,"actualIndependentlyRetainedChildScopes":children,"actualExactEvaluatedScopeClosureComplete":false,"boundedIncomplete":false,"hypotheticalOrLogicalScopeNotEstablished":true,"worldFactsAsserted":false}))
   }
   Expr::Not{child,..}=>{let(v,r)=self.eval(child,ctx,depth+1)?;let v=v.invert();(v,json!({"kind":"not","status":v.status(),"child":r,"absenceNotNegation":true}))}
   Expr::Given{guard,then,..}=>{
    let initial=self.max.saturating_sub(self.work);let mut remaining=initial;let normalized=guard_branches(guard,false,&mut remaining,self.grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4);self.work=self.work.saturating_add(initial-remaining);let branches=match normalized{Ok(Some(v))=>v,Ok(None)=>return Ok((Support::default(),json!({"kind":"given","status":"unknown","exactGuardAssumptionsNotEstablished":true}))),Err(e)if e.starts_with("E_RESOURCE")=>return Ok((Support::default(),json!({"kind":"given","status":"unknown","boundedIncomplete":true,"actualGuardResourceGap":e}))),Err(e)=>return Err(e)};
    let mut values=vec![];let mut proof=vec![];
    for mut branch in branches{
     if let Some(parent)=ctx{branch.extend(parent.assumptions.clone());}
     let Some(context)=self.context(branch,then)?else{values.push(Support::default());proof.push(json!({"status":"unknown","incompatibleOrIncompleteAssumptions":true,"actualExactEvaluatedScopeClosureComplete":false,"boundedIncomplete":self.work>=self.max||!self.blocker.is_null()}));continue;};
     let(v,r)=self.eval(then,Some(&context),depth+1)?;values.push(v);proof.push(json!({"assumptions":context.assumptions,"actualIsolatedReasoning":context.proof,"actualTargetProof":r,"status":v.status()}));
    }
    // A conclusion must hold across each explicit alternative assumption
    // set. A counterfactual conclusion is not a world observation.
    let v=Support{yes:!values.is_empty()&&values.iter().all(|r|r.yes),no:!values.is_empty()&&values.iter().all(|r|r.no)};
    (v,json!({"kind":"given","status":v.status(),"branches":proof,"hypotheticalOnly":true,"materialImplicationNotUsed":true}))
   }
  };Ok(result)
 }
}
fn render_atom(s:&Interaction,a:&Atom,grant:&Value,c:&AtomicBool)->Result<Option<String>,String>{
 if s.language=="en"{realize_scoped_leaf(s,&json!(a),grant,c)}else{surface_graph::realize_multilingual(s,a,grant,c).map(|r|r.and_then(|v|v["text"].as_str().map(str::to_owned)))}
}
fn operator(lang:&str,kind:&str)->&'static str{match(lang,kind){
 ("fr","all")=>" et ",("fr","any")=>" ou ",("fr","given")=>"si ",("fr","then")=>", alors ",("fr","not")=>"non pas ",("de","all")=>" und ",("de","any")=>" oder ",("de","given")=>"wenn ",("de","then")=>", dann ",("de","not")=>"nicht ",("ja","all")=>"、かつ ",("ja","any")=>"、または ",("ja","given")=>"もし ",("ja","then")=>" なら、",("ja","not")=>"否定：",(_,"all")=>" and ",(_,"any")=>" or ",(_,"given")=>"if ",(_,"then")=>", then ",_=>"not "
}}
fn status_label(lang:&str,kind:&str)->&'static str{match(lang,kind){
 ("fr","supported")=>"Les éléments établis étayent cette conclusion.",("fr","refuted")=>"Les éléments établis étayent le contraire.",("fr","inconsistent")=>"Les éléments établis se contredisent.",("fr",_)=>"Les éléments actuels ne permettent pas de trancher.",
 ("de","supported")=>"Die belegten Informationen stützen diese Schlussfolgerung.",("de","refuted")=>"Die belegten Informationen stützen das Gegenteil.",("de","inconsistent")=>"Die belegten Informationen widersprechen sich.",("de",_)=>"Die vorliegenden Informationen reichen nicht für eine eindeutige Antwort.",
 ("ja","supported")=>"現在の証拠はこの結論を裏付けています。",("ja","refuted")=>"現在の証拠は反対の結論を裏付けています。",("ja","inconsistent")=>"証拠が互いに矛盾しています。",("ja",_)=>"現在の証拠では結論を確定できません。",(_,"supported")=>"The established evidence supports that conclusion.",(_,"refuted")=>"The established evidence supports the opposite.",(_,"inconsistent")=>"The established evidence is contradictory.",_=>"The current evidence does not settle that conclusion."
}}
fn proof_surface(s:&Interaction,a:&Atom,grant:&Value,c:&AtomicBool,budget:&mut u64)->Result<Option<String>,String>{if *budget<16{return Ok(None);}*budget-=16;let mut local=grant.clone();local["work"]=json!(16u64.max((*budget).min(grant["work"].as_u64().unwrap_or(0))));match render_atom(s,a,&local,c){Ok(v)=>Ok(v),Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),Err(e)=>Err(e)}}
fn quantified_explanation(s:&Interaction,proof:&Value,grant:&Value,c:&AtomicBool,out:&mut Vec<String>,budget:&mut u64)->Result<(),String>{
 let readings=proof["actualScopedQuantifierProof"]["readings"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut shown=BTreeSet::new();for r in readings{if *budget==0{break;}*budget-=1;let operator=r["operator"].as_str().unwrap_or("");let key=json!([operator,r["status"],r["symbolicEntailmentEstablished"],r["knownAffirmativeAssignments"],r["knownContraryAssignments"]]).to_string();if !shown.insert(key){continue;}
  if r["symbolicEntailmentEstablished"]==true{let trivial=r["symbolicEntailment"]["trivialRestrictionEntailment"]==true;let text=match(s.language.as_str(),trivial,operator){("fr",true,_)=>"La conclusion découle directement d’une condition de restriction énoncée.",("de",true,_)=>"Die Schlussfolgerung ergibt sich unmittelbar aus einer der genannten Einschränkungen.",("ja",true,_)=>"結論は述べられた制約条件の一つから直接導かれます。",(_,true,_)=>"The conclusion follows directly from one of the stated restrictions.", ("fr",false,"universal")=>"La règle est démontrée pour un membre arbitraire satisfaisant les restrictions, et pas seulement pour les exemples observés.",("de",false,"universal")=>"Die Regel gilt für ein beliebiges Mitglied, das die Einschränkungen erfüllt, nicht nur für beobachtete Beispiele.",("ja",false,"universal")=>"この規則は、観察例だけでなく制約を満たす任意の成員について証明されています。",(_,false,"universal")=>"The source-rule proof applies to an arbitrary member satisfying the restrictions, not just the observed examples.",("fr",false,_)=>"La preuve d’exclusion porte sur un membre arbitraire satisfaisant les restrictions, et non sur la simple absence d’exemple.",("de",false,_)=>"Der Ausschluss gilt für ein beliebiges Mitglied, das die Einschränkungen erfüllt, nicht bloß wegen eines fehlenden Beispiels.",("ja",false,_)=>"排除の証明は、単なる例の欠如ではなく、制約を満たす任意の成員に対するものです。",_=>"The exclusion follows from a proof for an arbitrary member satisfying the restrictions, not merely from the absence of an example."};out.push(text.into());}
  let contrary=operator=="universal";let witness_proof=if contrary{&r["contraryProof"]}else{&r["affirmativeProof"]};let Some(solution)=witness_proof["solutions"].as_array().and_then(|v|v.first())else{continue;};let Ok(bind)=decode::<Bindings>(&solution["bindings"],"actual original quantified witness")else{continue;};let Ok(conclusion)=decode::<Atom>(&r["conclusion"],"actual quantified conclusion")else{continue;};let ground=semantic::substitute_atom(&if contrary{conclusion.opposite()}else{conclusion},&bind)?;if ground.validate(true).is_err()||!solution["evidence"].as_array().is_some_and(|rows|rows.iter().any(|w|w["atom"]==json!(ground)&&w["supportsRequestedPolarity"]==true)){continue;}
  let Some(surface)=proof_surface(s,&ground,grant,c,budget)?else{continue;};let intro=match(s.language.as_str(),contrary){("fr",true)=>"Un contre-exemple attesté :",("fr",false)=>"Un exemple attesté :",("de",true)=>"Ein belegtes Gegenbeispiel:",("de",false)=>"Ein belegtes Beispiel:",("ja",true)=>"確認された反例：",("ja",false)=>"確認された例：",(_,true)=>"A witnessed counterexample:",_=>"A witnessed example:"};out.push(format!("{intro} {surface}"));
 }
 Ok(())
}
fn owner_rule_explanations(s:&Interaction,proof:&Value,grant:&Value,c:&AtomicBool,out:&mut Vec<String>,budget:&mut u64)->Result<(),String>{
 let mut agenda=vec![proof];let mut rules=BTreeSet::new();
 while let Some(node)=agenda.pop(){if *budget==0||c.load(Ordering::Acquire){break;}*budget-=1;
  if let Some(rows)=node["actualOwnerConditionalRuleWitnesses"].as_array(){for witness in rows{let Some(id)=witness["actualOriginalOwnerConditionalRule"]["id"].as_str()else{continue;};if !rules.insert(id){continue;}let Ok(expression)=decode::<Expr>(&witness["actualOriginalOwnerConditionalExpression"],"original independently admitted owner conditional rule")else{continue;};let mut local=grant.clone();local["work"]=json!(*budget);let rendered=scope_surface::render(s,&expression,&local,c)?;*budget=(*budget).saturating_sub(rendered.work);let Some(text)=rendered.text else{continue;};
    let lead=match s.language.as_str(){"fr"=>"J’applique aussi la condition que vous aviez formulée :", "de"=>"Dabei verwende ich auch die von dir angegebene Bedingung:", "ja"=>"以前示された条件も適用しています：", _=>"This uses the condition you previously stated:"};out.push(format!("{lead} {text}."));
  }}
  match node{Value::Object(m)=>agenda.extend(m.values().filter(|v|v.is_object()||v.is_array())),Value::Array(a)=>agenda.extend(a.iter().filter(|v|v.is_object()||v.is_array())),_=>{}}
 }
 Ok(())
}
fn explain_proof(s:&Interaction,proof:&Value,grant:&Value,c:&AtomicBool,out:&mut Vec<String>,budget:&mut u64)->Result<(),String>{
 if *budget==0{return Ok(());}*budget-=1;match proof["kind"].as_str(){
  Some("canonical-proof-dag")=>{for row in proof["actualProofNodes"].as_array().into_iter().flatten(){let child=&row["proof"];if child["kind"]=="ground"{explain_proof(s,child,grant,c,out,budget)?;}}},
  Some("ground"|"event")=>{let rows=if proof["kind"]=="event"{&proof["actualRelationProofs"]}else{&proof["proofs"]};for row in rows.as_array().into_iter().flatten(){let status=row["status"].as_str().unwrap_or("unknown");let Ok(atom)=decode::<Atom>(&row["atom"],"direct composed proof surface")else{continue;};if matches!(status,"unknown"|"inconsistent"){continue;}let a=if status=="refuted"{atom.opposite()}else{atom};if let Some(text)=proof_surface(s,&a,grant,c,budget)?{if !out.contains(&text){out.push(text);}}}},
  Some("quantified")=>quantified_explanation(s,proof,grant,c,out,budget)?,
  Some("all"|"any")=>for child in proof["children"].as_array().into_iter().flatten(){explain_proof(s,child,grant,c,out,budget)?;},
  Some("given")=>{let mut represented=BTreeSet::new();for branch in proof["branches"].as_array().into_iter().flatten(){if *budget==0{break;}let status=branch["status"].to_string();if !represented.insert(status.clone()){continue;}let mut clauses=vec![];let mut all=true;for a in branch["assumptions"].as_array().into_iter().flatten(){let Ok(a)=decode::<Atom>(a,"source assumption surface")else{all=false;break;};if let Some(v)=proof_surface(s,&a,grant,c,budget)?{clauses.push(v.trim_end_matches(['.','?','!','。','？','！']).to_owned());}else{all=false;break;}}if !all||clauses.is_empty(){represented.remove(&status);continue;}let mut targets=vec![];explain_proof(s,&branch["actualTargetProof"],grant,c,&mut targets,budget)?;if !targets.is_empty(){out.push(format!("{}{}{}{}",operator(&s.language,"given"),clauses.join(operator(&s.language,"all")),operator(&s.language,"then"),targets.join(" ")));}else{represented.remove(&status);}}},
  // Negation operates on an entire composed expression; its child's
  // positive explanation alone could reverse the intended assertion.
  _=>{}
 }Ok(())
}
fn contains_unresolved(expr:&Expr)->bool{match expr{Expr::Unresolved{..}=>true,Expr::All{children,..}|Expr::Any{children,..}=>children.iter().any(contains_unresolved),Expr::Given{guard,then,..}=>contains_unresolved(guard)||contains_unresolved(then),Expr::Not{child,..}=>contains_unresolved(child),_=>false}}
fn contains_given(expr:&Expr)->bool{match expr{Expr::Given{..}=>true,Expr::All{children,..}|Expr::Any{children,..}=>children.iter().any(contains_given),Expr::Not{child,..}=>contains_given(child),_=>false}}
fn binding_query_count(expr:&Expr)->usize{match expr{Expr::BindingQuery{..}=>1,Expr::All{children,..}|Expr::Any{children,..}|Expr::Unresolved{children,..}=>children.iter().map(binding_query_count).sum(),Expr::Given{guard,then,..}=>binding_query_count(guard).saturating_add(binding_query_count(then)),Expr::Not{child,..}=>binding_query_count(child),_=>0}}
/// A conditional open question preserves its original query scope. Do not
/// flatten a WH arm under OR/NOT into Boolean existential truth or merge
/// independently bound question roles across coordinated children.
fn qualified_conditional_binding_scope(expr:&Expr,conditional:bool)->bool{match expr{
 Expr::BindingQuery{..}=>conditional,
 Expr::Given{guard,then,..}=>binding_query_count(guard)==0&&qualified_conditional_binding_scope(then,true),
 Expr::All{children,..}=>binding_query_count(expr)==0||children.iter().all(|c|binding_query_count(c)>0&&qualified_conditional_binding_scope(c,conditional)),
 Expr::Any{..}|Expr::Not{..}|Expr::Unresolved{..}=>binding_query_count(expr)==0,
 _=>true}}
/// Reuse the actual native finite-clause composer for the premise of a
/// contextual question. The matrix is a discourse operation, not a
/// fabricated factual leaf. Guard token ownership is returned explicitly
/// so matrix reference analysis cannot confuse a premise entity with the
/// earlier topic it conditions.
pub(super) fn contextual_guard_readings(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,memory:u64,work:usize,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|r|r["head"]==0).and_then(id)else{return Ok(None);};let scope=super::super::source_requested_operation::semantic_scope_for_graph(s,model,graph,s.source_text_origin_offset,memory/4,true,c)?;
 if scope["unassignedOriginalTokens"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}let mut edges=scope["scopeEdges"].as_array().into_iter().flatten().filter(|e|e["parentClauseTokenId"].as_u64()==Some(root)&&e["actualPredictedAttachment"]=="advcl").cloned().collect::<Vec<_>>();
 let matrix=scope["clauses"].as_array().into_iter().flatten().find(|r|r["clauseTokenId"].as_u64()==Some(root)).cloned().unwrap_or(Value::Null);
 let interrogative=|n:&Value|matches!(n["partOfSpeech"].as_str(),Some("PRON"|"ADV"|"DET"))&&n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int"));
 // An elliptical guard can expose only interrogative force, while the
 // prior objective supplies the omitted matrix proposition. Admit this
 // from exact structural attachment (never a surface phrase match).
 let mut elided_matrix=BTreeSet::<u64>::new();let root_is_question_fragment=nodes.iter().find(|n|id(n)==Some(root)).is_some_and(interrogative);
 if edges.is_empty(){
  let markers=matrix["originalClauseMarkers"].as_array().into_iter().flatten().filter(|m|m["candidateOperatorMeanings"].as_array().is_some_and(|v|v.iter().any(|k|k=="conditional-trigger"||k=="exception-condition"))).cloned().collect::<Vec<_>>();
  let force=nodes.iter().filter(|n|n["head"].as_u64()==Some(root)&&matches!(role(n),"advmod"|"discourse"|"dep")&&interrogative(n)&&!nodes.iter().any(|child|child["head"]==n["id"])).filter_map(id).collect::<BTreeSet<_>>();
  // A WH argument is not omitted matrix force; it remains part of a
  // genuine new binding query. Only an independent non-argument WH
  // fragment and one original subordinate marker qualify here.
  if force.len()!=1||markers.len()!=1||root_is_question_fragment{return Ok(None);}elided_matrix=force;
  edges.push(json!({"parentClauseTokenId":Value::Null,"childClauseTokenId":root,"actualPredictedAttachment":"elliptical-contextual-guard","originalOperatorMarkers":markers,"originalEmbeddedClausePredicate":matrix["predicate"],"actualOriginalImplicitMatrixForceTokenIds":elided_matrix}));
 }
 edges.sort_by_key(|e|e["originalEmbeddedClausePredicate"]["originalSpan"][0].as_u64());
 let pack=if model.language=="en"{None}else{match control_language_structure::multilingual_pack::get(&model.language,memory){Ok(Some(p))if p.model.revision==model.revision=>Some(p),Ok(_)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}};
 let mut composer=Composer{s,model,pack,graph,scope:&scope,memory,rank:0,cancel:c,used:BTreeSet::new(),active:BTreeSet::new(),work:0,max_work:work};let mut guards=Vec::<Expr>::new();let mut original_edges=Vec::<Value>::new();
 for mut edge in edges{let Some(child)=edge["childClauseTokenId"].as_u64()else{return Ok(None);};let markers=edge["originalOperatorMarkers"].as_array().map(Vec::as_slice).unwrap_or(&[]);let [marker]=markers else{return Ok(None);};let meanings=marker["candidateOperatorMeanings"].as_array().cloned().unwrap_or_default();let conditional=meanings.iter().any(|v|v=="conditional-trigger");let exceptional=meanings.iter().any(|v|v=="exception-condition");if !conditional&&!exceptional{return Ok(None);}let kind=exceptional&&!conditional;let ambiguous=meanings.len()!=1;if marker["originalMarkerModifiers"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}
  let Some((mut skip,operator))=composer.marker_scope(child,markers)?else{return Ok(None);};if edge["actualPredictedAttachment"]=="elliptical-contextual-guard"{skip.extend(elided_matrix.iter().copied());}edge["actualCompleteOperatorTokenScope"]=operator;let rows=composer.scope(child,0,&skip)?;if rows.is_empty(){return Ok(None);}let rows=rows.into_iter().map(|r|if ambiguous{Expr::Unresolved{children:vec![r],source_operator:json!({"actualOriginalGuardMarkerMeaningAlternatives":meanings,"actualOriginalScopeEdge":edge,"actualNoConditionalOrTemporalInterpretationAssumed":true})}}else if kind{Expr::Not{child:Box::new(r),source_operator:edge.clone()}}else{r}).collect::<Vec<_>>();if guards.is_empty(){guards=rows;}else{let mut next=BTreeMap::new();let mut resident=0;for a in &guards{for b in &rows{composer.add_candidate(&mut next,Expr::All{children:vec![a.clone(),b.clone()],source_operator:json!({"actualIndependentMatrixConditionalAttachments":true,"actualOriginalAdditionalConditionalEdge":edge})},&mut resident)?;}}guards=next.into_values().collect();}original_edges.push(edge);
 }
 let all=nodes.iter().filter_map(id).collect::<BTreeSet<_>>();let guard_ids=composer.used.difference(&elided_matrix).copied().collect::<BTreeSet<_>>();let matrix_ids=all.difference(&guard_ids).copied().collect::<BTreeSet<_>>();if guard_ids.is_empty()||matrix_ids.is_empty(){return Ok(None);}
 let elliptical=if !elided_matrix.is_empty(){matrix_ids==elided_matrix&&!matrix_ids.contains(&root)}else if root_is_question_fragment{matrix_ids.iter().all(|i|nodes.iter().find(|n|id(n)==Some(*i)).is_some_and(|n|interrogative(n)||n["partOfSpeech"]=="PUNCT"))}else{false};
 if !elliptical&&!matrix_ids.contains(&root){return Ok(None);}let matrix_owned=matrix["ownedSourceTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();if elided_matrix.is_empty()&&!matrix_owned.is_disjoint(&guard_ids){return Ok(None);}if !elided_matrix.is_empty()&&!elliptical{return Ok(None);}
 let mut branch_rows=Vec::<Value>::new();let mut branches_complete=true;let mut remaining=work.saturating_sub(composer.work)as u64;let initial=remaining;
 for guard in &guards{match guard_branches(guard,false,&mut remaining,memory/4){Ok(Some(branches))=>branch_rows.push(json!({"actualOriginalGuardSemanticKey":guard.semantic_key(),"actualIndependentAssumptionAlternatives":branches})),Ok(None)=>{branches_complete=false;branch_rows.push(json!({"actualOriginalGuardSemanticKey":guard.semantic_key(),"actualGuardScopeRequiresIndependentHigherOrderInterpretation":true}));},Err(e)if e.starts_with("E_RESOURCE")=>{branches_complete=false;break;},Err(e)=>return Err(e)}}
 let tokens=nodes.iter().filter(|n|id(n).is_some_and(|i|guard_ids.contains(&i))).map(|n|json!({"actualOriginalTokenId":n["id"],"actualOriginalByteSpan":n["byteSpan"],"actualOriginalSurface":n["surface"]})).collect::<Vec<_>>();let min=tokens.iter().filter_map(|t|t["actualOriginalByteSpan"][0].as_u64()).min().unwrap_or(0);let max=tokens.iter().filter_map(|t|t["actualOriginalByteSpan"][1].as_u64()).max().unwrap_or(0);
 let flat=if branches_complete&&guards.len()==1{branch_rows.first().and_then(|r|r["actualIndependentAssumptionAlternatives"].as_array()).filter(|v|v.len()==1).map(|v|v[0].clone()).unwrap_or_else(||json!([]))}else{json!([])};
 Ok(Some(json!({"schema":"asterion.control.native-contextual-guard-scope/1","actualOriginalGuardExpressions":guards,"actualGuardSemanticKeys":guards.iter().map(Expr::semantic_key).collect::<Vec<_>>(),"actualOriginalGuardTokenIds":guard_ids,"actualOriginalGuardTokens":tokens,"actualOriginalMatrixTokenIds":matrix_ids,"actualOriginalMatrixClause":if elliptical{Value::Null}else{matrix},"actualImplicitMatrixProposition":elliptical,"actualOriginalImplicitMatrixForceTokenIds":if elliptical{json!(matrix_ids)}else{json!([])},"actualOriginalStructuralGuardEdges":original_edges,"actualIndependentAssumptionBranchReadings":branch_rows,"actualGuardBranchNormalizationComplete":branches_complete,"assumptions":flat,"originalSourceSpan":[min,max],"actualOriginalSourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalSourceStructureRevision":model.revision,"sourceLanguage":model.language,"isolatedHypotheticalOnly":true,"actualNoPremiseEntityUsedAsMatrixTopic":true,"actualSourceOperatorsNotFlattened":true,"actualGuardWorkConsumed":(composer.work as u64).saturating_add(initial.saturating_sub(remaining)),"externalEffectsAuthorized":false})))
}

fn scope_readings(s:&Interaction,model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>,graph:&Value,rank:usize,memory:u64,work:&mut usize,c:&AtomicBool)->Result<Vec<Expr>,String>{
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};
 if nodes.len()<5||(nodes.len()as u64).saturating_mul(2048)>memory{return Ok(vec![]);}
 let Some(root)=nodes.iter().find(|n|n["head"]==0).and_then(id)else{return Ok(vec![]);};
 let scope=super::super::source_requested_operation::semantic_scope_for_graph(s,model,graph,s.source_text_origin_offset,memory/4,rank==0,c)?;
 let Some(edges)=scope["scopeEdges"].as_array()else{return Ok(vec![]);};
 if scope["unassignedOriginalTokens"].as_array().is_none_or(|v|!v.is_empty())||edges.is_empty(){return Ok(vec![]);}
 let existing_composition=edges.len()>=2||edges.iter().any(|e|e["actualPredictedAttachment"]=="conj"&&e["originalOperatorMarkers"].as_array().is_some_and(|m|m.iter().any(|r|r["originalMarker"]["tokenId"].as_u64().and_then(|i|nodes.iter().find(|n|id(n)==Some(i))).and_then(|n|original_operator(&model.language,n))==Some("any"))));
 // Single conjunction, single condition, and independent WH arms retain
 // their existing qualified native routes; no compound answer is forced.
 let mut composer=Composer{s,model,pack,graph,scope:&scope,memory,rank,cancel:c,used:BTreeSet::new(),active:BTreeSet::new(),work:0,max_work:*work};
 let reading_result=composer.scope(root,0,&BTreeSet::new());*work=work.saturating_sub(composer.work);let readings=reading_result?;
 if composer.used.len()!=nodes.len()||nodes.iter().any(|n|id(n).is_none_or(|i|!composer.used.contains(&i))){return Ok(vec![]);}
 let distinct_scopes=readings.len()>1;Ok(readings.into_iter().filter(|r|if binding_query_count(r)>0{qualified_conditional_binding_scope(r,false)}else{existing_composition||distinct_scopes||contains_scoped(r)}).collect())
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if s.discourse["composedScopeAttemptedSource"]==s.source{return Ok(false);}
 if !registered_utterance(&s.source)||!s.meaning.is_null()||s.text.split_whitespace().take(4).count()<4{return Ok(false);}let lexical_fast=possible(&s.text);
 let question=s.text.trim_end().ends_with(['?','？']);
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(0);
 if work==0||(s.text.len()as u64).saturating_mul(64)>memory/4||memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let selection=automatic_language::candidates(s,grant)?;let mut candidate_languages=selection.languages.clone();if candidate_languages.is_empty()&&matches!(s.language.as_str(),"en"|"auto"){candidate_languages.push("en".into());}let mut total=BTreeMap::<String,(String,Expr)>::new();let mut parser_work=usize::try_from(work).unwrap_or(usize::MAX);let parser_initial=parser_work;
 for language in candidate_languages.iter().filter(|l|matches!(l.as_str(),"en"|"fr"|"de")){
  let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(language,memory)?};
  let model=if let Some(p)=pack{&p.model}else if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)}}else{continue;};
  if !lexical_fast{let tags=match control_language_structure::source_token_tag_evidence(model,&s.text,memory/4,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};let rows=tags["actualSourceTokenTagEvidence"].as_array().map(Vec::as_slice).unwrap_or(&[]);let clausal=rows.iter().filter(|v|v["actualPrimarySourceTag"].as_str().is_some_and(|t|t.starts_with("VERB")||t.starts_with("AUX"))).count();let linked=rows.iter().any(|v|v["actualPrimarySourceTag"].as_str().is_some_and(|t|t.starts_with("CCONJ")||t.starts_with("SCONJ")));if clausal<2||!linked{continue;}}
  let direct=control_language_structure::analyze(model,&s.text,memory,c)?;
  if !question&&!direct["tokens"].as_array().into_iter().flatten().any(|n|n["head"]==0&&n["tag"].as_str().is_some_and(|t|t.contains("Mood=Ind")&&t.contains("VerbForm=Fin"))){continue;}
  let scope=control_language_structure::conceptual_roles::structural_scope(model,&direct,&s.text,s.source_text_origin_offset).unwrap_or_default();
  if scope["scopeEdges"].as_array().is_none_or(|v|!v.iter().any(|e|e["actualPredictedAttachment"]=="conj"||e["actualPredictedAttachment"]=="advcl")){continue;}
  let structural_width=((work.ilog2()as usize)/2).max(1);let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,structural_width,structural_width,memory/4,c)?;
  for(rank,g)in std::iter::once(&direct).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){
   let scopes=match scope_readings(s,model,pack,g,rank,memory/2,&mut parser_work,c){Ok(v)=>v,Err(e)if e=="E_SCOPE_COMPOSITION_BOUND"=>{s.blocker=json!({"kind":"resource","detail":"original scope chart requires larger renewable work or memory grant","exactOriginalSourceRetained":true,"minimumWork":work.saturating_mul(2)});return Ok(true);},Err(e)=>return Err(e)};for expr in scopes{
    if !question&&(!matches!(expr,Expr::Given{..})||binding_query_count(&expr)>0){continue;}
    let key=json!([language,expr.semantic_key()]).to_string();total.entry(key).or_insert((language.clone(),expr));if crate::cognition::workspace::serialized_extent(&total)?.saturating_mul(8)>memory{s.blocker=json!({"kind":"memory","detail":"complete original logical scope alternatives require larger renewable allocation","exactOriginalSourceRetained":true});return Ok(true);}
   }
  }
 }
 if total.is_empty(){return Ok(false);}
 let languages=total.values().map(|(l,_)|l.as_str()).collect::<BTreeSet<_>>();if languages.len()!=1{return Ok(false);}
 let language=languages.first().unwrap().to_string();if language!="en"&&automatic_language::english_source_conflict(s,&selection,grant,c)?{return Ok(false);}
 let expressions=total.into_values().map(|(_,expr)|expr).collect::<Vec<_>>();if expressions.iter().any(|e|binding_query_count(e)>0)&&expressions.iter().any(|e|binding_query_count(e)==0){return Ok(false);}experience(s,"language.native-original-scope-chart",(parser_initial-parser_work)as u64,None,Value::Null);
 if question{finish(s,expressions,language,grant,c,Value::Null)}else{source_rules::declare(s,expressions,language,grant)}
}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct ComposedProofCursor{source:String,source_hash:String,#[serde(default)]source_offset:u64,#[serde(default)]project:Option<String>,revision:String,time:Option<i64>,language:String,expressions:Vec<Expr>,reference:Value,parse_phase:String,rows:Vec<Value>,native_ground_cursor:Option<Value>,#[serde(default)]contextual_proof_memo:BTreeMap<String,Value>,minimum_scope_work:u64,total_work:u64}
fn finish(s:&mut Interaction,expressions:Vec<Expr>,language:String,_grant:&Value,_c:&AtomicBool,reference:Value)->Result<bool,String>{
 if expressions.is_empty()||s.discourse["composedScopeAttemptedSource"]==s.source{return Ok(false);}
 let cursor=ComposedProofCursor{source:s.source.clone(),source_hash:asterion_store::persistence::hash(s.text.as_bytes()),source_offset:s.source_text_origin_offset,project:super::super::meaning_context::project_identity(s),revision:s.knowledge.revision.clone(),time:s.time,language,expressions,reference,parse_phase:s.phase.clone(),rows:vec![],native_ground_cursor:None,contextual_proof_memo:BTreeMap::new(),minimum_scope_work:0,total_work:0};
 s.pending=Some(json!(cursor));s.phase="source-composed-proof".into();s.blocker=Value::Null;Ok(true)
}
fn resource_incomplete(proof:&Value)->bool{
 let mut todo=vec![proof];
 while let Some(v)=todo.pop(){if v["boundedIncomplete"]==true{return true;}match v{Value::Object(o)=>todo.extend(o.values()),Value::Array(a)=>todo.extend(a),_=>{}}}false
}
fn scope_proof_complete(proof:&Value)->bool{let mut pending=vec![proof];while let Some(v)=pending.pop(){if v["boundedIncomplete"]==true||v["actualExactEvaluatedScopeClosureComplete"]==false||v["actualNativeSourceReasoningBlocked"].is_object()||v["actualNativeQuantifiedSourceProofBlocked"].is_object()||v["eventOccurrenceOrHypotheticalRelationNotEstablished"]==true{return false;}if v["kind"]=="quantified"&&v["actualScopedQuantifierProof"]["complete"]!=true{return false;}match v{Value::Object(o)=>pending.extend(o.values()),Value::Array(a)=>pending.extend(a),_=>{}}}true}
fn guarded_project_live(s:&Interaction,record:&Value)->bool{
 let project=json!(super::super::meaning_context::project_identity(s));if let Some(value)=record.get("actualOriginalProjectIdentity"){return *value==project;}
 // Legacy records have no cross-project authority. Only the unscoped
 // collection may use them, never a concrete project with no exact pin.
 project.is_null()
}
fn guarded_reference_live(s:&Interaction,reference:&Value)->Result<bool,String>{
 if reference["actualContextualGuardReference"]!=true{return Ok(true);}let expected_lease=reference["actualOriginalLiveGuardLease"].as_str();if expected_lease.is_some(){if super::super::meaning_context::ephemeral_elysium_context(s)!=expected_lease||!turn_synthesis::live_expression_source(s,&s.source){return Ok(false);}}else if !registered_utterance(&s.source){return Ok(false);}let guard=&reference["actualOriginalGuardScope"];let witness=&reference["actualOriginalContextOperation"];let text=witness["originalContinuationText"].as_str().unwrap_or(&s.text);if guard["actualOriginalSourceSha256"]!=asterion_store::persistence::hash(text.as_bytes())||witness["actualMatrixTokenScopeComplete"]!=true||witness["actualMatrixNegated"]==true||reference["externalEffectsAuthorized"]!=false{return Ok(false);}
 if let Some(source)=witness["originalContinuationSource"].as_str(){if expected_lease.is_some()&&!turn_synthesis::live_expression_source(s,source){return Ok(false);}if !super::super::meaning_context::contextual_owner_source(s,source)||source!=s.source&&!conversation_graph::entries(s).iter().any(|r|r["originalSource"]==source&&r["originalText"]==text){return Ok(false);}}
 if let Some(identity)=reference["actualRetainedGuardedInquiryIdentity"].as_str(){let Some(record)=discourse_purpose::query_identity(s,identity)else{return Ok(false);};return Ok(guarded_project_live(s,&record)&&record["queryIntentSupersededBy"].is_null()&&record["digest"]==reference["actualRetainedGuardedInquiryDigest"]&&record["originalSource"]==reference["originalUtteranceSource"]&&discourse_purpose::original_query_references_live(s,&record["query"]));}
 if let Some(source)=reference["actualRetainedGuardedDesiredGoalSource"].as_str(){let Some(record)=goal_deliberation::guarded_goal_record(s,source,&reference["actualRetainedGuardedDesiredGoalIdentity"])else{return Ok(false);};return Ok(reference["actualOriginalDesiredGoalRecordDigest"]==digest("control.contextual-guarded-desired-goal",&record)?);}
 Ok(false)
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 if flat_query::active(s){return flat_query::advance(s,grant,c);}
 let mut cursor:ComposedProofCursor=decode(s.pending.as_ref().ok_or("E_CONTINUATION: missing original composed proof cursor")?,"resumable original composed scope")?;
 if cursor.source!=s.source||cursor.source_hash!=asterion_store::persistence::hash(s.text.as_bytes())||cursor.source_offset!=s.source_text_origin_offset||cursor.project!=super::super::meaning_context::project_identity(s)||cursor.revision!=s.knowledge.revision||cursor.time!=s.time||cursor.rows.len()>cursor.expressions.len(){return Err("E_REVISION: original composed proof scope changed".into());}
 if !guarded_reference_live(s,&cursor.reference)?{s.pending=None;reject(s,"original-contextual-guard-target-changed",json!({"actualOriginalTargetNoLongerRevalidated":true,"actualNoDifferentPriorObjectiveSubstituted":true,"externalEffectsAuthorized":false}));return Ok(());}
 let mut remaining=grant["work"].as_u64().unwrap_or(10000);let start=remaining;let mut blocked=Value::Null;
 while cursor.rows.len()<cursor.expressions.len()&&remaining>0&&!c.load(Ordering::Acquire){
  if cursor.minimum_scope_work>remaining{blocked=json!({"kind":"renewable-work-grant","minimumWork":cursor.minimum_scope_work,"requestedWork":cursor.minimum_scope_work,"completeOriginalReadingsRetained":true,"renewableResourceBudget":true});break;}
  let index=cursor.rows.len();let expression=&cursor.expressions[index];let initial=remaining;
  let canonical=if contains_scoped(expression)||source_rules::available(s){None}else{super::super::meaning_context::composed_ground_proof(s,&json!(expression),cursor.native_ground_cursor.as_ref(),&mut remaining,c)?};
  let (status,proof)=if let Some((status,proof,pending))=canonical{
   if let Some(pending)=pending{cursor.native_ground_cursor=Some(pending);if let Some(needed)=proof["minimumSerializedProofMemory"].as_u64(){blocked=json!({"kind":"memory","minimumMemoryBytes":needed.saturating_mul(16),"exactGroundProofFrontierRetained":true});}break;}
   cursor.native_ground_cursor=None;(Support{yes:status.yes,no:status.no},proof)
  }else{
   if cursor.native_ground_cursor.is_some(){return Err("E_INTEGRITY: original native ground proof eligibility changed".into());}
   if remaining==0{break;}
   let available=remaining;let resident=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8).saturating_sub(crate::cognition::workspace::serialized_extent(&s.pending)?.saturating_mul(8)).saturating_add(crate::cognition::workspace::serialized_extent(&cursor.expressions)?.saturating_add(crate::cognition::workspace::serialized_extent(&cursor.rows)?).saturating_mul(8));let(status,proof,used,contextual_blocker)={let mut evaluator=Evaluator{s,grant,cancel:c,work:0,max:available,memo:&mut cursor.contextual_proof_memo,resident,blocker:Value::Null};let(status,proof)=evaluator.eval(expression,None,0)?;(status,proof,evaluator.work,evaluator.blocker)};remaining=remaining.saturating_sub(used);
   if resource_incomplete(&proof){let pending=cursor.contextual_proof_memo.values().any(|row|row["complete"]!=true);if pending{cursor.minimum_scope_work=contextual_blocker["minimumWork"].as_u64().unwrap_or(0);blocked=if contextual_blocker.is_null(){json!({"kind":"renewable-work-grant"})}else{contextual_blocker};blocked["actualOriginalConditionalOrQuantifiedFrontierRetained"]=json!(true);}else{cursor.minimum_scope_work=available.saturating_mul(2).max(available.saturating_add(1));blocked=json!({"kind":"renewable-work-grant","minimumWork":cursor.minimum_scope_work,"requestedWork":cursor.minimum_scope_work,"originalNonGroundScopeRetained":true,"actualCompletedNativeContextProofsRetained":true});}break;}
   (status,proof)
  };
  if initial==remaining{remaining=remaining.saturating_sub(1);}
  cursor.minimum_scope_work=0;cursor.contextual_proof_memo.clear();cursor.rows.push(json!({"actualOriginalScope":expression,"actualIndependentScopeProof":proof,"status":status.status(),"hypotheticalScope":contains_given(expression)}));
 }
 let used=start-remaining;cursor.total_work=cursor.total_work.saturating_add(used);experience(s,"language.native-composed-scope-proof",used,None,Value::Null);
 if cursor.rows.len()<cursor.expressions.len(){
  s.answers=json!({"status":"source-composed-proof-pending","actualOriginalReadingCount":cursor.expressions.len(),"actualCompletedReadings":cursor.rows.len(),"actualExactNativeGroundProofCursorRetained":cursor.native_ground_cursor.is_some(),"actualContextualNativeProofMemoCount":cursor.contextual_proof_memo.len(),"actualContextualProofContinuationCount":cursor.contextual_proof_memo.values().filter(|row|row["complete"]!=true).count(),"actualOriginalMeaningRetained":true,"externalEffectsAuthorized":false});
  s.pending=Some(json!(cursor));s.blocker=if c.load(Ordering::Acquire){json!({"kind":"interrupted"})}else{blocked};return Ok(());
 }
 let binding_surface_work=if cursor.expressions.iter().any(|e|binding_query_count(e)>0){binding_delivery::work_required(&cursor.rows)?}else{0};
 if remaining==0||remaining<binding_surface_work{s.answers=json!({"status":"source-composed-proof-rendering-pending","actualOriginalReadingCount":cursor.expressions.len(),"actualAllOriginalScopeProofsComplete":true,"externalEffectsAuthorized":false});s.pending=Some(json!(cursor));s.blocker=json!({"kind":"renewable-work-grant","actualNativeProofCompleteSurfacePending":true,"minimumWork":binding_surface_work.max(1)});return Ok(());}
 let mut surface_grant=grant.clone();surface_grant["work"]=json!(remaining);let parse_phase=cursor.parse_phase.clone();let result=render_finished(s,cursor.expressions,cursor.language,&surface_grant,c,cursor.reference,cursor.rows,cursor.total_work)?;
 if !result{s.discourse["composedScopeAttemptedSource"]=json!(s.source);s.pending=None;s.blocker=Value::Null;s.phase=parse_phase;}
 Ok(())
}
fn render_finished(s:&mut Interaction,expressions:Vec<Expr>,language:String,grant:&Value,c:&AtomicBool,reference:Value,rows:Vec<Value>,used:u64)->Result<bool,String>{
 if expressions.iter().all(|e|binding_query_count(e)>0){
  let previous=std::mem::replace(&mut s.language,language.clone());let result=binding_delivery::compose(s,&expressions,&rows);let(response,delivery,complete)=match result{Ok(v)=>v,Err(e)=>{s.language=previous;return Err(e);}};
  let surface_work=binding_delivery::work_required(&rows)?;s.total_work=s.total_work.saturating_add(surface_work);
  let closure=complete&&rows.iter().all(|r|scope_proof_complete(&r["actualIndependentScopeProof"]));
  // Distinct scenario answers are a completed branch table, not a single
  // invariant yes/no answer. Keep separate context scope for every tuple.
  let invariant=closure&&delivery["actualBindingOutcomeInvariantAcrossContexts"]==true;
  let status=if closure{"source-conditional-binding-results"}else{"unknown"};
  s.meaning=json!({"act":"source-composed-scope-query","composition":"asterion.control.composed-source-scope/1","originalUtteranceSource":s.source,"actualIndependentCompleteScopeCount":expressions.len(),"actualRetainedUnresolvedScopeCount":0,"actualSourceSemanticScopeComplete":true,"actualOriginalScopes":expressions,"actualPreviousComposedScopeReference":reference,"actualConditionalBindingProjection":true,"allSourceTokensAccountedFor":true,"externalEffectsAuthorized":false});
  s.answers=json!({"status":status,"actualScopeReadings":rows,"actualNativeConditionalBindingDelivery":delivery,"answerInvariantAcrossCompleteReadings":invariant,"actualUnresolvedScopeReadingCount":if closure{0}else{1},"closureComplete":closure,"actualExactOriginalScopeProofComplete":closure,"actualCompleteSourceConditionalBindingTable":closure,"actualEvaluationWork":used,"actualNativeScopeSurfaceWork":surface_work,"actualEvaluationTime":s.time,"actualNoInvariantBindingClaimWhenContextsDiffer":true,"absenceIsFalse":false,"causalIdentificationEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":response,"basis":"actual-composed-source-conditional-binding-proof"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;return Ok(true);
 }
 let statuses=rows.iter().filter_map(|r|r["status"].as_str()).collect::<BTreeSet<_>>();
 let unresolved_count=expressions.iter().filter(|v|contains_unresolved(v)).count();let invariant=statuses.len()==1&&unresolved_count==0;let status=if unresolved_count>0{if expressions.len()>1{"ambiguous"}else{"unknown"}}else if invariant{statuses.first().copied().unwrap_or("unknown")}else{"ambiguous"};
 let previous=std::mem::replace(&mut s.language,language.clone());
 let result=(||->Result<(String,u64,Vec<Value>,bool),String>{
  let mut output=if unresolved_count>0{match language.as_str(){"fr"=>"J’ai identifié les propositions, mais le lien exact entre elles reste à préciser.","de"=>"Die einzelnen Aussagen sind erkannt, aber ihre genaue Verknüpfung ist noch ungeklärt.","ja"=>"個々の命題は識別できましたが、それらの正確な関係は未確定です。",_=>"I identified the clauses, but their exact relationship still needs clarification."}.to_owned()}else if invariant{if expressions.iter().any(contains_given){match (language.as_str(),status){
   ("fr","supported")=>"Sous les hypothèses indiquées, les règles et éléments établissent la conclusion.",("fr","refuted")=>"Sous les hypothèses indiquées, les éléments établissent le contraire.",("fr",_)=>"Sous les hypothèses indiquées, la conclusion n'est pas établie sans ambiguïté.",
   ("de","supported")=>"Unter den genannten Annahmen folgt die Schlussfolgerung aus den Regeln und Belegen.",("de","refuted")=>"Unter den genannten Annahmen ist das Gegenteil belegt.",("de",_)=>"Unter den genannten Annahmen ist die Schlussfolgerung nicht eindeutig belegt.",
   ("ja","supported")=>"述べられた仮定の下では、規則と証拠が結論を裏付けています。",("ja","refuted")=>"述べられた仮定の下では、反対の結論が証拠によって裏付けられています。",("ja",_)=>"述べられた仮定の下でも、結論は一意に確定できません。",(_,"supported")=>"Under the stated assumptions, the rules and evidence support the conclusion.",(_,"refuted")=>"Under the stated assumptions, the evidence supports the opposite.",_=>"Under the stated assumptions, the conclusion is not unambiguously established."
  }}else{status_label(&language,status)}.to_owned()}else{match language.as_str(){"fr"=>"Les lectures possibles n'ont pas la même réponse.","de"=>"Die möglichen Lesarten führen zu unterschiedlichen Antworten.","ja"=>"考えられる解釈によって答えが異なります。",_=>"The possible readings lead to different answers."}.to_owned()};
  // Preserve actual distinct logical readings. Equal proof outcomes
  // do not certify distinct original scope presentations.
  let mut displayed=BTreeSet::new();let mut represented=BTreeSet::new();let mut receipts=vec![];let mut presentation_complete=true;
  let initial_surface=grant["work"].as_u64().unwrap_or(0);let mut surface_budget=initial_surface;
  for(index,(expr,row))in expressions.iter().zip(&rows).enumerate(){
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: composed original scope response".into());}
   let identity=digest("control.exact-original-scope-surface-meaning",&json!([expr,row["status"],contains_unresolved(expr)]))?;
   if represented.contains(&identity){continue;}if surface_budget==0{presentation_complete=false;continue;}
   surface_budget-=1;let mut local=grant.clone();local["work"]=json!(surface_budget);
   let rendered=scope_surface::render(s,expr,&local,c)?;surface_budget=surface_budget.saturating_sub(rendered.work);
   let mut receipt=rendered.proof;receipt["actualOriginalReadingIndex"]=json!(index);receipt["actualScopeProofOutcome"]=row["status"].clone();
   receipt["actualOriginalScopeReadingIdentity"]=json!(identity);
   if let Some(text)=rendered.text{
    // A materially different original scope yielding the same text is
    // an unresolved realization ambiguity, not independent scope coverage.
    if displayed.insert((text.clone(),row["status"].to_string())){
     output.push_str("\n");let start=output.len();output.push_str(&text);let end=output.len();
     receipt["actualResponseScopeByteSpan"]=json!([start,end]);receipt["actualResponseScopeSha256"]=json!(asterion_store::persistence::hash(text.as_bytes()));
     output.push_str(". ");if !invariant{output.push_str(status_label(&language,if contains_unresolved(expr){"unknown"}else{row["status"].as_str().unwrap_or("unknown")}));}
     if rendered.complete{represented.insert(identity);}else{presentation_complete=false;}
    }else{receipt["actualDifferentScopeIndistinguishableInSurface"]=json!(true);presentation_complete=false;}
   }else{presentation_complete=false;}
   receipts.push(receipt);
  }
  if !presentation_complete{output.push_str(match language.as_str(){"fr"=>" Les éléments affichés ne couvrent pas encore toute la portée logique d’origine.","de"=>" Die dargestellten Aussagen decken noch nicht den gesamten ursprünglichen logischen Geltungsbereich ab.","ja"=>" 表示された内容は、元の論理的範囲のすべてをまだ表現していません。",_=>" The displayed explanation does not yet express the complete original logical scope."});}
  if invariant&&expressions.len()==1{let mut explanation=vec![];owner_rule_explanations(s,&rows[0]["actualIndependentScopeProof"],grant,c,&mut explanation,&mut surface_budget)?;explain_proof(s,&rows[0]["actualIndependentScopeProof"],grant,c,&mut explanation,&mut surface_budget)?;if !explanation.is_empty(){output.push_str("\n");output.push_str(&explanation.join(" "));}}
  Ok((output,initial_surface.saturating_sub(surface_budget),receipts,presentation_complete))
 })();
 let(mut response,surface_work,scope_surfaces,scope_presentation_complete)=match result{Ok(v)=>v,Err(e)=>{s.language=previous;return Err(e);}};if reference["actualDesiredConditionsNotAsserted"]==true{response.push_str(match language.as_str(){"fr"=>" Cette évaluation concerne les conditions souhaitées, et non l’exécution de l’objectif.","de"=>" Diese Bewertung betrifft die gewünschten Bedingungen, nicht die Ausführung des Ziels.","ja"=>"これは望ましい条件の評価であり、目標の実行ではありません。",_=>" This assesses the desired conditions under those assumptions, not execution of the goal."});}if response.is_empty(){s.language=previous;return Ok(false);}s.total_work=s.total_work.saturating_add(surface_work);let scoped_complete=unresolved_count==0&&rows.iter().all(|r|scope_proof_complete(&r["actualIndependentScopeProof"]));
 s.meaning=json!({"act":"source-composed-scope-query","composition":"asterion.control.composed-source-scope/1","originalUtteranceSource":s.source,"actualIndependentCompleteScopeCount":expressions.len().saturating_sub(unresolved_count),"actualRetainedUnresolvedScopeCount":unresolved_count,"actualSourceSemanticScopeComplete":unresolved_count==0,"actualOriginalScopes":expressions,"actualPreviousComposedScopeReference":reference,"allSourceTokensAccountedFor":true,"externalEffectsAuthorized":false});
 s.answers=json!({"status":status,"actualScopeReadings":rows,"answerInvariantAcrossCompleteReadings":invariant&&unresolved_count==0,"actualUnresolvedScopeReadingCount":unresolved_count,"closureComplete":scoped_complete,"actualGlobalFactualClosureComplete":s.knowledge.complete(),"actualExactOriginalScopeProofComplete":scoped_complete,"actualEvaluationWork":used,"actualNativeScopeSurfaceWork":surface_work,"actualNativeScopeSurfacePrograms":scope_surfaces,"actualCompleteOriginalScopePresentation":scope_presentation_complete,"actualScopePresentationOwnerSource":s.source,"actualScopePresentationOwnerTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualScopePresentationKnowledgeRevision":s.knowledge.revision,"actualScopePresentationResponseSha256":asterion_store::persistence::hash(response.as_bytes()),"actualEvaluationTime":s.time,"boundedScopeEvaluation":rows.iter().any(|r|r["actualIndependentScopeProof"]["boundedIncomplete"]==true),"absenceIsFalse":false,"causalIdentificationEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 if reference["actualDesiredConditionsNotAsserted"]==true{s.answers["actualOriginalDesiredGoalConditionAssessmentOnly"]=json!(true);s.answers["actualGoalExecutionEstablished"]=json!(false);s.answers["actualWholeObjectiveFulfillmentEstablished"]=json!(false);} s.responses.push(json!({"text":response,"basis":"actual-composed-source-scope-proof"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}

/// Scope proof success and complete original scope communication are
/// independent. Reopen exact original semantic expressions and verify
/// their own actual emitted byte spans, not a status or a shared phrase.
pub(super) fn verified_delivery(s:&Interaction,answer:&str)->bool{
 let a=&s.answers;if a["actualScopePresentationResponseSha256"].is_null(){return true;}
 if s.meaning["act"]!="source-composed-scope-query"||s.meaning["actualConditionalBindingProjection"]==true||a["actualScopePresentationOwnerSource"]!=s.source||a["actualScopePresentationOwnerTextSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||a["actualScopePresentationKnowledgeRevision"]!=s.knowledge.revision||a["actualCompleteOriginalScopePresentation"]!=true||a["externalEffectsAuthorized"]!=false{return false;}
 let Some(response)=s.responses.iter().find(|r|r["basis"]=="actual-composed-source-scope-proof"&&r["text"].as_str().is_some_and(|text|a["actualScopePresentationResponseSha256"]==asterion_store::persistence::hash(text.as_bytes()))).and_then(|r|r["text"].as_str())else{return false;};if !answer.contains(response){return false;}
 let(Ok(expressions),Some(rows),Some(receipts))=(decode::<Vec<Expr>>(&s.meaning["actualOriginalScopes"],"original evaluated logical scopes"),a["actualScopeReadings"].as_array(),a["actualNativeScopeSurfacePrograms"].as_array())else{return false;};
 if expressions.is_empty()||expressions.len()!=rows.len(){return false;}
 let mut expected=BTreeSet::new();
 for(expr,row)in expressions.iter().zip(rows){
  if row["actualOriginalScope"]!=json!(expr)||contains_unresolved(expr){return false;}
  let Ok(identity)=digest("control.exact-original-scope-surface-meaning",&json!([expr,row["status"],contains_unresolved(expr)]))else{return false;};expected.insert(identity);
 }
 let mut presented=BTreeSet::new();let mut end=0;
 for receipt in receipts{
  let Some(index)=receipt["actualOriginalReadingIndex"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v<expressions.len())else{return false;};
  let expr=&expressions[index];let row=&rows[index];let Ok(identity)=digest("control.exact-original-scope-surface-meaning",&json!([expr,row["status"],contains_unresolved(expr)]))else{return false;};
  if receipt["actualOriginalScopeReadingIdentity"]!=identity||receipt["actualScopeProofOutcome"]!=row["status"]||receipt["actualCompleteOriginalScopePresented"]!=true||receipt["actualDifferentScopeIndistinguishableInSurface"]==true||!presented.insert(identity){return false;}
  if receipt["actualOriginalLogicalScope"]!=expr.semantic_key()&&receipt["actualOriginalLogicalScopeDigest"].as_str()!=digest("control.exact-original-scope-surface-meaning",&expr.semantic_key()).ok().as_deref(){return false;}
  let Some((start,finish))=receipt["actualResponseScopeByteSpan"][0].as_u64().zip(receipt["actualResponseScopeByteSpan"][1].as_u64()).and_then(|(a,b)|usize::try_from(a).ok().zip(usize::try_from(b).ok()))else{return false;};
  let Some(text)=response.get(start..finish).filter(|v|!v.trim().is_empty())else{return false;};
  if start<end||receipt["actualResponseScopeSha256"]!=asterion_store::persistence::hash(text.as_bytes())||receipt["actualExactScopeSurfaceText"].is_string()&&receipt["actualExactScopeSurfaceText"]!=text||receipt["actualExactScopeSurfaceSha256"].is_string()&&receipt["actualExactScopeSurfaceSha256"]!=asterion_store::persistence::hash(text.as_bytes()){return false;}end=finish;
 }
 presented==expected
}

pub(super) fn direct_declared_conditional_proof(s:&Interaction,a:&Atom,checkpoint:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if !source_rules::relevant_for(s,a)||a.validate(true).is_err(){return Ok(None);}
 Ok(Some(contextual_quantifier::advance_ground(s,std::slice::from_ref(a),&[],checkpoint,grant,c)?))
}
/// The same isolated original-source closure is useful for a retained
/// ordinary condition even without an explicit new conditional rule:
/// a qualified acquired relation can supply its original grounded premise.
pub(super) fn contextual_condition_relevant(s:&Interaction,a:&Atom)->bool{a.validate(true).is_ok()&&(source_rules::relevant_for(s,a)||a.predicate!="source_scoped_predication"&&super::role_equivalence_learning::has_original_role_mapping(s,&a.predicate,a.arguments.len()))}
pub(super) fn contextual_condition_proof(s:&Interaction,a:&Atom,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if !contextual_condition_relevant(s,a){return Ok(None);}
 Ok(Some(contextual_quantifier::advance_ground(s,std::slice::from_ref(a),&[],None,grant,c)?))
}
pub(super) fn direct_declared_conditional_explanation(s:&Interaction,proof:&Value,grant:&Value,c:&AtomicBool)->Result<Vec<String>,String>{let mut out=vec![];let mut budget=grant["work"].as_u64().unwrap_or(0);owner_rule_explanations(s,proof,grant,c,&mut out,&mut budget)?;Ok(out)}
pub(super) fn declared_conditional_query_bridge(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{flat_query::begin(s,grant,c)}
pub(super) fn flat_declared_query_relevant(s:&Interaction,q:&Value)->bool{flat_query::relevant(s,q)}
pub(super) fn evaluate_flat_declared_query(s:&Interaction,q:&Value,checkpoint:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{flat_query::evaluate(s,q,checkpoint,grant,c)}
/// A previously independently admitted canonical query can require the
/// same local source closure even when its variables are not grounded.
pub(super) fn retained_original_query_context_relevant(s:&Interaction,atoms:&[Atom])->bool{
 !atoms.is_empty()&&atoms.iter().all(|a|a.predicate!="source_scoped_predication"&&a.validate(false).is_ok())&&atoms.iter().any(|a|source_rules::relevant_for(s,a)||super::role_equivalence_learning::has_original_role_mapping(s,&a.predicate,a.arguments.len()))
}
pub(super) fn advance_retained_original_query_context(s:&Interaction,atoms:&[Atom],act:&str,excluded:Option<&Value>,checkpoint:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if !retained_original_query_context_relevant(s,atoms){return Ok(None);}
 Ok(Some(contextual_quantifier::advance_query(s,atoms,act,excluded,checkpoint,grant,c)?))
}
/// Extract all exact relation dependencies without turning the original
/// conditional/quantified/negated expression into a factual conjunction.
pub(super) fn retained_scope_dependencies(scopes:&Value)->Result<Option<Vec<Atom>>,String>{
 fn collect(expr:&Expr,out:&mut BTreeMap<String,Atom>)->Result<bool,String>{match expr{
  Expr::Ground{atoms,..}|Expr::Event{atoms,..}=>{if atoms.is_empty(){return Ok(false);}for a in atoms{if a.validate(true).is_err(){return Ok(false);}out.insert(a.key(),a.clone());}},
  Expr::BindingQuery{atoms,..}=>{if atoms.is_empty(){return Ok(false);}for a in atoms{if a.validate(false).is_err(){return Ok(false);}out.insert(a.key(),a.clone());}},
  Expr::Quantified{reading,..}=>{let premises=decode::<Vec<Atom>>(&reading["premises"],"original quantified scope dependencies")?;let head=decode::<Atom>(&reading["conclusion"],"original quantified scope dependency conclusion")?;for a in premises.into_iter().chain(std::iter::once(head)){if a.validate(false).is_err(){return Ok(false);}out.insert(a.key(),a);}},
  Expr::All{children,..}|Expr::Any{children,..}=>{if children.is_empty(){return Ok(false);}for child in children{if !collect(child,out)?{return Ok(false);}}},
  Expr::Not{child,..}=>if !collect(child,out)?{return Ok(false);},
  Expr::Given{guard,then,..}=>if !collect(guard,out)?||!collect(then,out)?{return Ok(false);},
  Expr::Unresolved{..}=>return Ok(false)
 }Ok(true)}
 let expressions=decode::<Vec<Expr>>(scopes,"retained original composite expressions")?;let mut result=BTreeMap::new();for expr in &expressions{if !collect(expr,&mut result)?{return Ok(None);}}Ok((!result.is_empty()).then(||result.into_values().collect()))
}
pub(super) fn declared_rule_dependency_edges(s:&Interaction)->Vec<(Atom,Atom)>{source_rules::dependency_edges(s)}
pub(super) fn declared_rule_scope_pin(s:&Interaction)->Result<String,String>{source_rules::current_pin(s)}
/// Explicit owner-selected prior purpose enters the original native
/// composite evaluator with its exact historical source scope, not a
/// flattened new question. No current truth is taken from the old answer.
pub(super) fn resume_retained_scope(s:&mut Interaction,record:&Value,language:&str,source_witness:&Value)->Result<bool,String>{
 let q=&record["query"];if q["exactComposedNativeQueryScopeVerified"]!=true||record["actualOriginalProjectIdentity"]!=json!(super::super::meaning_context::project_identity(s))||!record["originalSource"].as_str().is_some_and(registered_utterance){return Ok(false);}
 let Some(atoms)=retained_scope_dependencies(&q["actualOriginalScopes"])?else{return Ok(false);};if json!(atoms)!=q["atoms"]{return Ok(false);}
 let Some(text)=record["originalText"].as_str()else{return Ok(false);};if record["actualOriginalQuestionSha256"]!=asterion_store::persistence::hash(text.as_bytes()){return Ok(false);}
 let expressions=decode::<Vec<Expr>>(&q["actualOriginalScopes"],"original selected composite inquiry")?;
 let time=decode(&record["originalTime"],"original selected composite query time")?;let old=s.time;s.time=time;
 let reference=json!({"actualRetainedCompositeInquiryIdentity":record["queryIdentity"],"actualOriginalInquiryDigest":record["digest"],"originalUtteranceSource":record["originalSource"],"originalSourceTextSha256":record["actualOriginalQuestionSha256"],"originalSourceSpan":record["actualAbsoluteOriginalSourceSpan"],"originalQueryTime":time,"sourceRoots":record["meaningRoots"],"actualCurrentSelectorWitness":source_witness,"priorTruthNotReplayedWithoutProof":true,"externalEffectsAuthorized":false});
 let result=finish(s,expressions,language.into(),&Value::Null,&AtomicBool::new(false),reference);if !matches!(&result,Ok(true)){s.time=old;}result
}

pub(super) fn resume_contextual_guarded_target(s:&mut Interaction,guard:&Value,target:&Value,witness:&Value,language:&str,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if guard["schema"]!="asterion.control.native-contextual-guard-scope/1"||guard["externalEffectsAuthorized"]!=false||guard["actualSourceOperatorsNotFlattened"]!=true||witness["actualMatrixTokenScopeComplete"]!=true||witness["actualMatrixNegated"]==true{return Ok(false);}
 let source_hash=guard["actualOriginalSourceSha256"].as_str().unwrap_or("");let source_text=witness["originalContinuationText"].as_str().unwrap_or(&s.text);if source_hash!=asterion_store::persistence::hash(source_text.as_bytes()){return Ok(false);}
 for token in guard["actualOriginalGuardTokens"].as_array().into_iter().flatten(){let Some((a,b))=token["actualOriginalByteSpan"][0].as_u64().zip(token["actualOriginalByteSpan"][1].as_u64())else{return Ok(false);};if source_text.get(a as usize..b as usize)!=token["actualOriginalSurface"].as_str(){return Ok(false);}}
 let guards=decode::<Vec<Expr>>(&guard["actualOriginalGuardExpressions"],"original independently admitted contextual guard trees")?;if guards.is_empty()||guard["actualGuardSemanticKeys"]!=json!(guards.iter().map(Expr::semantic_key).collect::<Vec<_>>()){return Ok(false);}
 let mut targets=Vec::<Expr>::new();let mut reference=json!({"actualContextualGuardReference":true,"actualOriginalGuardScope":guard,"actualOriginalContextOperation":witness,"actualOriginalTargetScope":target,"actualPriorTruthNotReplayedWithoutProof":true,"actualExternalExecutionNotAuthorized":true,"externalEffectsAuthorized":false});let old_time=s.time;reference["actualOriginalLiveGuardLease"]=json!(super::super::meaning_context::ephemeral_elysium_context(s));if !registered_utterance(&s.source)&&reference["actualOriginalLiveGuardLease"].is_null(){return Ok(false);}
 if target["kind"]=="question"{
  let Some(identity)=target["identity"].as_str()else{return Ok(false);};let Some(record)=discourse_purpose::query_identity(s,identity)else{return Ok(false);};let query=&record["query"];if !guarded_project_live(s,&record)||!record["queryIntentSupersededBy"].is_null()||!discourse_purpose::original_query_references_live(s,query)||record["originalSource"]!=target["originalSource"]||record["originalText"]!=target["originalText"]{return Ok(false);}
  let time=decode(&record["originalTime"],"retained prior conditional query time")?;reference["actualRetainedGuardedInquiryIdentity"]=json!(identity);reference["actualRetainedGuardedInquiryDigest"]=record["digest"].clone();reference["originalUtteranceSource"]=record["originalSource"].clone();reference["originalQuestionTime"]=json!(time);reference["sourceRoots"]=record["meaningRoots"].clone();
  if query["exactComposedNativeQueryScopeVerified"]==true{targets=decode::<Vec<Expr>>(&query["actualOriginalScopes"],"prior retained original composed query target")?;}
  else if query["act"]=="scoped-quantified-query"{for reading in query["readings"].as_array().into_iter().flatten(){targets.push(Expr::Quantified{reading:reading.clone(),source_surface:record["originalText"].as_str().unwrap_or("").into()});}}
  else if query["exactNativeQueryScopeVerified"]==true{let atoms=decode::<Vec<Atom>>(&query["atoms"],"prior exact query under actual contextual guard")?;if atoms.is_empty()||atoms.iter().any(|a|a.validate(false).is_err()){return Ok(false);}targets.push(Expr::BindingQuery{atoms,act:query["act"].as_str().unwrap_or("query").to_owned(),excluded:query["excludedBinding"].clone(),evidence:json!({"actualRetainedOriginalQueryScope":query,"actualRetainedOriginalQuerySource":record["originalSource"],"actualOriginalQuestionDigest":record["digest"],"actualCurrentContextSelectsEarlierQuestionNotNewFact":true}),source_surface:record["originalText"].as_str().unwrap_or("").into()});}
  s.time=time;
 }else if target["kind"]=="goal"{
  // Goal conditions are desired content, never assumed facts. Only the
  // actually retained independently derived goal scope is assessed.
  let Some(source)=target["originalSource"].as_str()else{return Ok(false);};let Some(record)=goal_deliberation::guarded_goal_record(s,source,&target["identity"])else{return Ok(false);};
  if record["externalEffectsAuthorized"]!=false{return Ok(false);}let actual=decode::<Vec<Atom>>(&record["goals"],"actual original desired goal conditions")?;if actual.is_empty()||actual.iter().any(|a|a.validate(true).is_err()){return Ok(false);}let represented=target["conditions"].as_array().into_iter().flatten().filter(|r|r["kind"]=="desired-goal-condition").filter_map(|r|decode::<Atom>(&r["atom"],"actual retained desired condition").ok()).collect::<Vec<_>>();if represented.len()!=actual.len()||represented.iter().map(Atom::key).collect::<BTreeSet<_>>()!=actual.iter().map(Atom::key).collect::<BTreeSet<_>>(){return Ok(false);}
  reference["actualRetainedGuardedDesiredGoalSource"]=json!(source);reference["actualRetainedGuardedDesiredGoalIdentity"]=target["identity"].clone();reference["actualOriginalDesiredGoalRecordDigest"]=json!(digest("control.contextual-guarded-desired-goal",&record)?);reference["actualDesiredConditionsNotAsserted"]=json!(true);reference["actualGoalExecutionEstablished"]=json!(false);reference["sourceRoots"]=target["sourceRoots"].clone();
  targets.push(Expr::Ground{atoms:actual,evidence:json!({"actualRetainedOriginalDesiredGoal":target["identity"],"actualOriginalGoalSource":source,"actualOriginalDesiredContentNotFactualAssertion":true,"actualNoGoalExecutionAuthorized":true})});
 }else{return Ok(false);}
 if targets.is_empty(){s.time=old_time;return Ok(false);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut expressions=Vec::new();let mut extent=0u64;for premise in &guards{for target in &targets{let expr=Expr::Given{guard:Box::new(premise.clone()),then:Box::new(target.clone()),source_operator:json!({"actualOriginalContextualGuardOperator":true,"actualSourceGuardSemanticKey":premise.semantic_key(),"actualPairedRetainedGoalOrQuestion":reference["actualOriginalTargetScope"]["identity"],"actualLogicalNotPhysicalCause":true})};extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&expr)?.saturating_mul(8));if extent>memory/4{s.time=old_time;return Ok(false);}expressions.push(expr);}}
 let result=finish(s,expressions,language.into(),grant,c,reference);if !matches!(&result,Ok(true)){s.time=old_time;}result
}

/// Re-evaluate the exact retained original compositional question on the
/// same live knowledge engine. The past expression and source time remain
/// immutable; no child question can overwrite the current correction or
/// use its utterance as new truth authority.
pub(super) fn reassess_retained_scope(s:&mut Interaction,record:&Value,checkpoint:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let query=&record["query"];if query["exactComposedNativeQueryScopeVerified"]!=true||record["actualOriginalProjectIdentity"]!=json!(super::super::meaning_context::project_identity(s))||record["worldFactsAsserted"]!=false||record["externalEffectsAuthorized"]!=false{return Ok(json!({"complete":false,"blocker":{"kind":"original-composite-scope-not-qualified"}}));}
 let Some(text)=record["originalText"].as_str()else{return Ok(json!({"complete":false}));};if record["actualOriginalQuestionSha256"]!=asterion_store::persistence::hash(text.as_bytes())||!record["originalSource"].as_str().is_some_and(registered_utterance){return Err("E_INTEGRITY: original composed inquiry source".into());}
 let Some(dependencies)=retained_scope_dependencies(&query["actualOriginalScopes"])?else{return Ok(json!({"complete":false,"blocker":{"kind":"original-composite-dependency-unresolved"}}));};if json!(dependencies)!=query["atoms"]{return Err("E_INTEGRITY: original composed inquiry dependencies changed".into());}
 let expressions=decode::<Vec<Expr>>(&query["actualOriginalScopes"],"retained original composite inquiry")?;let time=decode(&record["originalTime"],"retained composite inquiry time")?;
 let previous_time=s.time;let previous_language=s.language.clone();let previous_phase=std::mem::take(&mut s.phase);let previous_meaning=std::mem::take(&mut s.meaning);let previous_answers=std::mem::take(&mut s.answers);let previous_pending=s.pending.take();let previous_blocker=std::mem::take(&mut s.blocker);let previous_responses=std::mem::take(&mut s.responses);let previous_attempt=s.discourse.get("composedScopeAttemptedSource").cloned();let before=s.total_work;
 let result=(||->Result<Value,String>{
  s.time=time;let language=if matches!(previous_language.as_str(),"en"|"fr"|"de"|"ja"){previous_language.clone()}else{record["originalLanguage"].as_str().unwrap_or("en").into()};s.language=language.clone();
  let rule_pin=source_rules::current_pin(s)?;let reference=json!({"actualCurrentDeclaredSourceRuleScopePin":rule_pin,"actualAutomaticPriorCompositeInquiryReassessment":true,"actualOriginalInquiryDigest":record["digest"],"actualOriginalInquiryIdentity":record["queryIdentity"],"originalUtteranceSource":record["originalSource"],"originalSourceTextSha256":record["actualOriginalQuestionSha256"],"originalSourceSpan":record["actualAbsoluteOriginalSourceSpan"],"originalQueryTime":time,"sourceRoots":record["meaningRoots"],"actualCurrentChangingSource":s.source,"priorTruthNotReplayedWithoutProof":true,"externalEffectsAuthorized":false});
  let current_hash=asterion_store::persistence::hash(s.text.as_bytes());let project=super::super::meaning_context::project_identity(s);
  let cursor=checkpoint.and_then(|v|decode::<ComposedProofCursor>(v,"retained composite proof continuation").ok()).filter(|p|p.source==s.source&&p.source_hash==current_hash&&p.source_offset==s.source_text_origin_offset&&p.project==project&&p.revision==s.knowledge.revision&&p.language==language&&p.time==time&&p.reference==reference&&json!(p.expressions)==json!(expressions)).unwrap_or_else(||ComposedProofCursor{source:s.source.clone(),source_hash:current_hash,source_offset:s.source_text_origin_offset,project,revision:s.knowledge.revision.clone(),time,language,expressions,reference,parse_phase:"source-composed-reassessment-no-fallback".into(),rows:vec![],native_ground_cursor:None,contextual_proof_memo:BTreeMap::new(),minimum_scope_work:0,total_work:0});
  s.pending=Some(json!(cursor));s.phase="source-composed-proof".into();s.blocker=Value::Null;advance(s,grant,c)?;
  let used=s.total_work.saturating_sub(before);if s.phase=="done"&&s.meaning["act"]=="source-composed-scope-query"&&s.answers["closureComplete"]==true{return Ok(json!({"complete":true,"answer":s.answers,"response":s.responses.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(" "),"progress":{"workThisGrant":used},"actualOriginalComposedScopeReassessed":true}));}
  Ok(json!({"complete":false,"checkpoint":s.pending,"blocker":if s.phase=="done"{json!({"kind":"complete-composite-dependencies-not-established","actualOriginalQuestionRetained":true})}else{s.blocker.clone()},"progress":{"workThisGrant":used}}))
 })();
 s.time=previous_time;s.language=previous_language;s.phase=previous_phase;s.meaning=previous_meaning;s.answers=previous_answers;s.pending=previous_pending;s.blocker=previous_blocker;s.responses=previous_responses;if let Some(v)=previous_attempt{s.discourse["composedScopeAttemptedSource"]=v;}else{s.discourse.as_object_mut().map(|d|d.remove("composedScopeAttemptedSource"));}result
}
pub(super) fn declared_rule_roots(s:&Interaction)->BTreeSet<String>{source_rules::roots(s)}
pub(super) fn surviving_declared_rules(s:&Interaction,removed:&BTreeSet<String>)->Value{source_rules::surviving(s,removed)}
/// Retain the actual admitted compositional formula, not a flattened bag of
/// its atoms. A future query can re-evaluate it against changed evidence.
pub(super) fn retained_focus(s:&Interaction)->Value{
 if s.meaning["act"]!="source-composed-scope-query"{return Value::Null;}
 let scopes=&s.meaning["actualOriginalScopes"];
 if scopes.as_array().is_none_or(|v|v.is_empty())||!crate::cognition::workspace::serialized_extent(scopes).is_ok_and(|n|n<=if s.meaning_memory_grant==0{4<<20}else{s.meaning_memory_grant/16}){return Value::Null;}
 json!({"actualOriginalScopes":scopes,"originalScopeSource":s.source,"originalUtteranceSource":s.source,"originalSourceTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalSourceLanguage":s.language,"originalResponseStatus":s.answers["status"],"originalQueryTime":s.answers["actualEvaluationTime"],"scopePreservedNotFlattened":true})
}
fn prior_scope(s:&Interaction)->Option<Value>{
 for row in conversation_graph::entries(s){if row["originalSource"]==s.source&&row["originalUtteranceByteSpan"][1].as_u64().is_some_and(|end|end>s.source_text_origin_offset){continue;}
  let scope=&row["actualComposedScopeFocus"];if scope.is_object()&&scope["originalScopeSource"]==row["originalSource"]&&row["originalText"].as_str().is_some_and(|t|scope["originalSourceTextSha256"]==asterion_store::persistence::hash(t.as_bytes())){return Some(scope.clone());}break;
 }None
}
pub(super) fn available(s:&Interaction)->bool{prior_scope(s).is_some()}
pub(super) fn followup(s:&mut Interaction,intent:&Value,language:&str,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !matches!(intent["operation"].as_str(),Some("verify"|"explain"))||intent["isolatedConditionalScope"].is_object()||intent["actualExplicitNominalReferenceConstraints"].as_array().is_some_and(|v|!v.is_empty()){return Ok(false);}
 let Some(scope)=prior_scope(s)else{return Ok(false);};let expressions=decode::<Vec<Expr>>(&scope["actualOriginalScopes"],"retained composed scope")?;
 if expressions.is_empty(){return Ok(false);}
 let reference=json!({"originalUtteranceSource":scope["originalScopeSource"],"sourceRoots":[scope["originalScopeSource"]],"originalSourceTextSha256":scope["originalSourceTextSha256"],"originalQueryTime":scope["originalQueryTime"],"actualCurrentContextOperation":intent,"priorTruthNotReplayedWithoutProof":true});
 // If the original scope was explicitly time-indexed, retain it unless
 // the current request supplied an independent actual time.
 let old_time=s.time;if s.time.is_none(){s.time=decode(&scope["originalQueryTime"],"retained composed scope time")?;}
 let r=finish(s,expressions,language.to_owned(),grant,c,reference);if !matches!(&r,Ok(true)){s.time=old_time;}r
}

pub(super) fn quantified_role_context_relevant(s:&Interaction,readings:&Value)->bool{contextual_quantifier::relevant(s,readings)}
pub(super) fn evaluate_contextual_quantifier_readings(s:&Interaction,readings:&Value,checkpoint:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Value,String>{contextual_quantifier::advance_ordinary(s,readings,checkpoint,grant,c)}

pub(super) fn validated_binding_result(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{match binding_delivery::validate_result(s,grant,c){Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),result=>result}}
