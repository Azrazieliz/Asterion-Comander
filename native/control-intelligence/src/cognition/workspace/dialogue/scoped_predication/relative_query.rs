//! Relational interpretation of restrictive descriptions. A relative gap
//! is a bound argument of its original antecedent, never a new participant.
//! Complete source dependency alternatives enter the ordinary typed proof
//! engine; class membership and every restrictive clause must hold jointly.
use super::*;

struct Builder<'a>{s:&'a Interaction,model:&'a control_language_structure::StructureModel,pack:Option<&'a control_language_structure::multilingual_pack::Pack>,nodes:&'a [Value],index:BTreeMap<u64,usize>,children:BTreeMap<u64,Vec<u64>>,covered:BTreeSet<u64>,active:BTreeSet<u64>,binders:BTreeMap<u64,nested_query::Binder>,classes:Vec<Value>,links:Vec<Value>,factors:Vec<Vec<(Atom,Value)>>,definite:BTreeSet<String>,requested:BTreeSet<String>,memory:u64,c:&'a AtomicBool}
impl Builder<'_>{
 fn node(&self,i:u64)->Option<Value>{self.index.get(&i).and_then(|j|self.nodes.get(*j)).cloned()}
 fn kids(&self,i:u64)->Vec<u64>{self.children.get(&i).cloned().unwrap_or_default()}
 fn claim(&mut self,i:u64)->bool{self.node(i).is_some_and(|n|span(&n).is_some_and(|(a,b)|a<b&&self.s.text.get(a..b)==n["surface"].as_str()))&&self.covered.insert(i)}
 fn nominal(&mut self,i:u64,slot:usize)->Result<Option<Value>,String>{
  let Some(n)=self.node(i)else{return Ok(None);};if !self.claim(i){return Ok(None);}let mut name=vec![n.clone()];let mut relatives=vec![];let mut definite=false;let mut indefinite=false;let mut query_marker=false;
  for k in self.kids(i){let t=self.node(k).unwrap();match rel(&t){
   "acl:relcl" if matches!(pos(&n),"NOUN"|"PROPN")=>{let Some((_,end))=span(&n)else{return Ok(None);};let mut agenda=vec![k];let mut visited=BTreeSet::new();let mut first=usize::MAX;while let Some(x)=agenda.pop(){if !visited.insert(x){return Ok(None);}let Some(child)=self.node(x)else{return Ok(None);};if pos(&child)=="PUNCT"&&matches!(child["surface"].as_str(),Some(","|"，"|"、")){return Ok(None);}if let Some((a,_))=span(&child){first=first.min(a);}agenda.extend(self.kids(x));}if first>=end&&self.s.text.get(end..first).is_some_and(|v|v.contains([',','，','、'])){return Ok(None);}relatives.push(k);},
   "punct" if self.kids(k).is_empty()=>{if !self.claim(k){return Ok(None);}},
   "flat"|"flat:name"|"fixed" if pos(&n)=="PROPN"&&self.kids(k).is_empty()=>{if !self.claim(k){return Ok(None);}name.push(t);},
   "det" if self.kids(k).is_empty()&&feature(tag(&t),"PronType")==Some("Int")=>{if !self.claim(k){return Ok(None);}query_marker=true;},
   "det" if self.kids(k).is_empty()&&feature(tag(&t),"PronType").is_none()&&!tag(&t).contains("Polarity=Neg")=>{if !self.claim(k){return Ok(None);}match feature(tag(&t),"Definite"){Some("Def")=>definite=true,Some("Ind")=>indefinite=true,_=>return Ok(None)}},
   _=>return Ok(None),
  }}
  if definite&&indefinite{return Ok(None);}let binder=self.binders.get(&i);if query_marker&&binder.is_none(){return Ok(None);}let raw=n["surface"].as_str().unwrap_or("");let term=if let Some(b)=binder{let v=b.variable.clone();self.requested.insert(v.clone());json!({"var":v})}else if pos(&n)=="NOUN"{if !definite&&!indefinite&&relatives.is_empty(){return Ok(None);}let v=format!("relative_{}",span(&n).unwrap().0);if definite{self.definite.insert(v.clone());}json!({"var":v})}else if pos(&n)=="PROPN"{name.sort_by_key(|r|span(r).map(|p|p.0));json!(normalized(&name.iter().filter_map(|r|r["surface"].as_str()).collect::<Vec<_>>().join(" ")))}else if pos(&n)=="PRON"&&feature(tag(&n),"PronType")!=Some("Rel"){
   if self.model.language=="en"{let Ok(v)=open_frame_term(self.s,raw,slot,true)else{return Ok(None);};v}else{let Some(pack)=self.pack else{return Ok(None);};let Some(Ok((v,_)))=multilingual_references::resolve_in_source_scoped(self.s,&n,&pack.surface,slot,&self.s.text,&Value::Null)else{return Ok(None);};v}
  }else{return Ok(None);};
  if pos(&n)=="NOUN"{let Some(variable)=term["var"].as_str()else{return Ok(None);};let forms=source_lexical_forms::token_forms(self.model,&n,self.memory)?;self.classes.push(json!({"answerVariable":variable,"classDescriptor":normalized(raw),"classDescriptorSourceSpan":n["byteSpan"],"sourceNominalHead":raw,"actualOriginalClassLemmaEvidence":forms,"sourceClassNotDropped":true,"actualRestrictiveNominal":true,"actualOriginalNominalDefiniteness":if definite{"definite"}else if indefinite{"indefinite"}else{"interrogative-or-bare"}}));}
  for k in relatives{if !self.clause(k,Some((&term,&n)))?{return Ok(None);}}
  Ok(Some(term))
 }
 fn clause(&mut self,i:u64,antecedent:Option<(&Value,&Value)>)->Result<bool,String>{
  if self.c.load(Ordering::Acquire){return Err("E_CANCELLED: native relative clause composition".into());}let Some(n)=self.node(i)else{return Ok(false);};if !self.active.insert(i)||!self.claim(i)||pos(&n)!="VERB"||antecedent.is_some()&&rel(&n)!="acl:relcl"{return Ok(false);}
  // Ordinary binary source facts have no explicit tense/modal/aspect scope.
  // Do not flatten a past/future/participial/modal or quantified clause.
  if feature(tag(&n),"Tense").is_some_and(|v|v!="Pres")||feature(tag(&n),"Aspect").is_some()||feature(tag(&n),"Mood").is_some_and(|v|v!="Ind"&&v!="Int")||feature(tag(&n),"VerbForm").is_some_and(|v|v!="Fin"&&v!="Inf"){return Ok(false);}
  let mut roles=[None,None];let mut neg=vec![];let mut finite=feature(tag(&n),"VerbForm")==Some("Fin")||feature(tag(&n),"Tense")==Some("Pres");
  for k in self.kids(i){let t=self.node(k).unwrap();match rel(&t){
   "nsubj" if roles[0].is_none()=>roles[0]=Some(k),"obj" if roles[1].is_none()=>roles[1]=Some(k),
   "punct" if self.kids(k).is_empty()=>{if !self.claim(k){return Ok(false);}},
   "neg"|"advmod" if feature(tag(&t),"Polarity")==Some("Neg")||rel(&t)=="neg"||self.pack.is_some_and(|p|p.surface["negativeForms"].get(t["surface"].as_str().unwrap_or("").to_lowercase().as_str()).is_some())=>neg.push(k),
   "aux" if self.model.language=="en"&&self.kids(k).is_empty()&&feature(tag(&t),"Tense").is_none_or(|v|v=="Pres")=>{let forms=source_lexical_forms::token_forms(self.model,&t,self.memory)?;if (!self.model.semantic.as_ref().is_some_and(|space|space.lemmas(t["surface"].as_str().unwrap_or("")).into_iter().collect::<BTreeSet<_>>()==BTreeSet::from(["do".to_owned()]))&&words(&forms)!=vec!["do".to_owned()])||!self.claim(k){return Ok(false);}finite|=feature(tag(&t),"VerbForm")==Some("Fin")||feature(tag(&t),"Tense")==Some("Pres");},
   _=>return Ok(false),
  }}
  if !finite{return Ok(false);}let mut terms=vec![];let mut actual_gap=0;
  for(slot,role)in roles.into_iter().enumerate(){let Some(k)=role else{return Ok(false);};let t=self.node(k).unwrap();if feature(tag(&t),"PronType")==Some("Rel")&&pos(&t)=="PRON"{let Some((term,anchor))=antecedent else{return Ok(false);};if !self.kids(k).is_empty()||!self.claim(k){return Ok(false);}actual_gap+=1;self.links.push(json!({"actualAntecedent":anchor,"actualRelativeArgument":t,"actualRelativePredicate":n,"actualSharedTerm":term,"actualRelativeRoleSlot":slot,"actualBoundByOriginalDependency":true}));terms.push(term.clone());}else{let Some(term)=self.nominal(k,slot)?else{return Ok(false);};terms.push(term);}}
  if actual_gap!=(if antecedent.is_some(){1}else{0}){return Ok(false);}
  // Use the same independently scoped negation qualifier as full scoped
  // predication, including foreign discontinuous grammatical negation.
  let markers=neg.iter().filter_map(|k|self.node(*k)).collect::<Vec<_>>();let source=markers.iter().filter_map(|n|n["surface"].as_str().map(str::to_lowercase)).collect::<BTreeSet<_>>();let negative=!neg.is_empty();if negative{let valid=match self.model.language.as_str(){"fr"=>source.contains("pas")&&source.iter().all(|v|matches!(v.as_str(),"pas"|"ne"|"n'")),_=>markers.len()==1&&markers.iter().all(|t|rel(t)=="neg"||feature(tag(t),"Polarity")==Some("Neg"))};if !valid{return Ok(false);}for k in neg{if !self.kids(k).is_empty()||!self.claim(k){return Ok(false);}}}
  let forms=source_lexical_forms::token_forms(self.model,&n,self.memory)?;let raw=n["surface"].as_str().unwrap_or("").to_lowercase();let mut qualified=BTreeMap::<String,Value>::new();
  if let Some(pack)=self.pack{let rows=match control_language_structure::multilingual_surface::finite_role_candidates(&pack.surface,&raw,pack.finite_source_lemmas.get(&raw),feature(tag(&n),"Person"),feature(tag(&n),"Number"),Some("Pres"),Some("Ind"),self.memory/2,self.c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>vec![],Err(e)=>return Err(e)};for row in rows{if let Some(lemma)=row["lemma"].as_str(){qualified.insert(lemma.into(),json!({"actualOriginalFiniteRoleMorphology":row,"actualOriginalLemmaMorphology":forms.get(lemma)}));}}}
  else{let actual=self.model.semantic.as_ref().map(|space|space.lemmas(&raw)).unwrap_or_default();let mut bank=control_language_structure::lexical_knowledge::Bank::new(self.memory/4);for lemma in actual{let original=bank.original_candidates(&lemma,"v",self.c)?;if original.is_empty(){continue;}qualified.insert(lemma.clone(),json!({"actualOriginalSourceLemmaInventory":true,"actualOriginalLemmaMorphology":forms.get(&lemma),"actualOriginalVerbConceptIds":original.keys().collect::<Vec<_>>()}));}}
  let mut alternatives=BTreeMap::new();for(lemma,morph)in qualified{let predicate=if self.model.language=="en"{lemma.clone()}else{format!("{}:{lemma}",self.model.language)};let atom=Atom{predicate,arguments:terms.clone(),negative};if atom.validate(false).is_ok(){alternatives.insert(lemma.clone(),(atom,json!({"actualOriginalFinitePredicate":n,"actualSourceLemma":lemma,"actualOriginalMorphologicalEvidence":morph,"actualScopedNegationMarkers":markers,"actualSourceArgumentTerms":terms})));}}
  if alternatives.is_empty(){return Ok(false);}self.factors.push(alternatives.into_values().collect());self.active.remove(&i);Ok(true)
 }
}

/// The ordinary typed query machinery already has renewable proof search;
/// keep every supported complete dependency reading distinct until then.
/// Source lexical alternatives are not ranked by which answer happens to
/// exist. An exhausted grant never returns a truncated set of readings.
pub(in super::super) fn meanings(s:&Interaction,model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>,graphs:&[&Value],grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 if !s.text.trim_end().ends_with(['?','？'])||graphs.is_empty(){return Ok(vec![]);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=grant["work"].as_u64().unwrap_or(0);let mut out=BTreeMap::<String,Value>::new();let mut extent=0u64;
 for g in graphs{let Some(nodes)=g["tokens"].as_array()else{continue;};if !nodes.iter().any(|n|rel(n)=="acl:relcl"){continue;}if work<nodes.len()as u64{return Ok(vec![]);}work-=nodes.len()as u64;
  let roots=nodes.iter().filter(|n|n["head"]==0&&pos(n)=="VERB").filter_map(id).collect::<Vec<_>>();let [root]=roots.as_slice()else{continue;};let mut index=BTreeMap::new();let mut children=BTreeMap::<u64,Vec<u64>>::new();for(j,n)in nodes.iter().enumerate(){let Some(i)=id(n)else{continue;};index.insert(i,j);if let Some(h)=n["head"].as_u64(){children.entry(h).or_default().push(i);}}
  if index.len()!=nodes.len(){continue;}let mut b=Builder{s,model,pack,nodes,index,children,covered:BTreeSet::new(),active:BTreeSet::new(),binders:nested_query::binders(nodes,true),classes:vec![],links:vec![],factors:vec![],definite:BTreeSet::new(),requested:BTreeSet::new(),memory,c};
  if !b.clause(*root,None)?||b.covered.len()!=nodes.len()||b.links.is_empty()||b.classes.is_empty()||b.factors.len()<2||b.binders.len()!=b.requested.len(){continue;}
  // No graph-level content survives unless every semantic token was
  // covered by an actual original operand, role or grammatical operator.
  let mut combinations=vec![(Vec::<Atom>::new(),Vec::<Value>::new())];for factor in b.factors{let count=(combinations.len()as u64).saturating_mul(factor.len()as u64);if count>work{return Ok(vec![]);}work-=count;let mut next=vec![];let mut allocated=0u64;for(atoms,proofs)in combinations{for(atom,proof)in &factor{let mut a=atoms.clone();a.push(atom.clone());let mut p=proofs.clone();p.push(proof.clone());allocated=allocated.saturating_add(crate::cognition::workspace::serialized_extent(&(&a,&p))?.saturating_mul(8));if allocated.saturating_add(extent)>memory/4{return Ok(vec![]);}next.push((a,p));}}combinations=next;}
  for(atoms,proofs)in combinations{let meaning=json!({"act":"query","atoms":atoms,"sourceTypedAnswerConstraints":b.classes,"actualRelativeQueryProjection":{"requested":b.requested,"definite":b.definite,"existential":b.requested.is_empty()},"actualNativeRelativeClauseProgram":{"originalSource":s.source,"originalTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalStructure":g,"actualSharedAntecedentBindings":b.links,"actualOriginalFiniteRoleProofs":proofs,"actualCompleteSourceTokenCoverage":b.covered,"actualRestrictedMeaningNotWorldAssertion":true}});let key=json!([meaning["atoms"],meaning["sourceTypedAnswerConstraints"],meaning["actualRelativeQueryProjection"]]).to_string();if !out.contains_key(&key){extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&meaning)?.saturating_mul(8));if extent>memory/4{return Ok(vec![]);}out.insert(key,meaning);}}
 }Ok(out.into_values().collect())
}
