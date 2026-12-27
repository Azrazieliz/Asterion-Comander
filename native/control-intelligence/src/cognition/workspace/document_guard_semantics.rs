//! Source-qualified, order-independent clause-role equivalence. A source
//! condition is matched against an actual hypothetical premise by its rooted
//! dependency tree, not a bag of shared words. The proof does not identify a
//! real-world participant or assert that the hypothetical premise occurred.
use super::*;
use control_language_structure::{StructureModel,lexical_knowledge,interlingual_bank};
#[derive(Clone)]struct Token{raw:String,pos:String,role:String,features:Vec<String>,span:Value,children:Vec<u64>,article:Option<(String,Value)>}
struct Graph{root:u64,tokens:BTreeMap<u64,Token>,positive_class_scope:bool}
fn significant_features(tag:&str)->Vec<String>{
 let mut rows=tag.split('|').filter(|v|v.contains('=')&&matches!(v.split('=').next(),Some("Polarity"|"PronType"|"Poss"|"NumType"|"Number"|"Person"|"Tense"|"Aspect"|"Mood"|"Voice"|"Degree"|"VerbForm"|"VerbType"))).map(str::to_owned).collect::<Vec<_>>();rows.sort();rows
}
fn graph(clause:&Value)->Option<Graph>{
 let rows=clause["originalContentTokenWitnesses"].as_array()?;if rows.is_empty()||clause["unresolvedDeicticReference"]!=false{return None;}
 let root_span=&clause["originalPredicate"]["originalSpan"];let mut tokens=BTreeMap::new();let mut parents=BTreeMap::new();let mut root=None;
 for r in rows{let id=r["originalTokenId"].as_u64()?;let parent=r["originalParentTokenId"].as_u64()?;let mut role=r["role"].as_str()?.to_owned();if &r["originalSpan"]==root_span{if root.replace(id).is_some(){return None;}role="predicate".into();}
  let t=Token{raw:r["surface"].as_str()?.to_owned(),pos:r["originalPartOfSpeech"].as_str()?.to_owned(),role,features:significant_features(r["originalMorphology"].as_str()?),span:r["originalSpan"].clone(),children:Vec::new(),article:None};if tokens.insert(id,t).is_some(){return None;}parents.insert(id,parent);
 }
 let root=root?;
 // A demonstrably grammatical article is retained as a semantic binder on
 // its actual noun, not silently discarded. Negative/universal/numerical
 // determiners, compounds, pronouns and content particles stay in the tree.
 let mut articles=Vec::new();for (&id,t) in &tokens{if t.role!="det"||t.pos!="DET"||!t.features.iter().any(|f|f=="PronType=Art"){continue;}let row=rows.iter().find(|r|r["originalTokenId"].as_u64()==Some(id))?;let tag=row["originalMorphology"].as_str()?;let kind=if tag.contains("Definite=Ind"){"indefinite"}else if tag.contains("Definite=Def"){"definite"}else{continue;};let parent=*parents.get(&id)?;if parents.values().any(|&v|v==id)||tokens.get(&parent)?.pos!="NOUN"{continue;}articles.push((id,parent,kind.to_owned(),row.clone()));}
 for (id,parent,kind,witness) in articles{let target=tokens.get_mut(&parent)?;if target.article.is_some(){return None;}target.article=Some((kind,witness));tokens.remove(&id);parents.remove(&id);}
 let positive_class_scope=tokens.values().all(|t|!(t.pos=="AUX"&&t.role!="cop")&&!matches!(t.pos.as_str(),"PART"|"NUM")&&!t.features.iter().any(|f|matches!(f.as_str(),"Polarity=Neg"|"PronType=Neg"|"PronType=Tot"|"PronType=Ind")||f.starts_with("NumType=")))&&clause["localOperatorWitnesses"].as_array().is_some_and(|rows|rows.iter().all(|r|r["candidateOperatorFamilies"].as_array().is_some_and(|families|families.iter().all(|f|!matches!(f.as_str(),Some("negative-polarity"|"universal-quantifier"|"negative-quantifier"|"modal-or-auxiliary"|"conditional-mood"))))));
 for (&id,&parent) in &parents{if id==root{continue;}tokens.get_mut(&parent)?.children.push(id);}
 let mut seen=BTreeSet::new();let mut stack=vec![root];while let Some(id)=stack.pop(){if !seen.insert(id){return None;}stack.extend(tokens.get(&id)?.children.iter().copied());}if seen.len()!=tokens.len(){return None;}Some(Graph{root,tokens,positive_class_scope})
}
fn model(language:&str,memory:u64)->Result<Option<&'static StructureModel>,String>{match language{"en"|"auto"=>Ok(Some(control_language_structure::embedded::model(memory)?)),"fr"|"de"|"ja"=>Ok(control_language_structure::multilingual_pack::get(language,memory)?.map(|p|&p.model)),_=>Ok(None)}}
#[derive(Clone)]struct Lexical{forms:BTreeSet<String>,senses:BTreeSet<String>,complete:bool}
pub(super) struct Aligner{english:lexical_knowledge::Bank,foreign:interlingual_bank::Bank,cache:BTreeMap<(String,String,String),Lexical>,memory:u64,work:usize,cache_bytes:u64}
impl Aligner{
 pub(super) fn new(memory:u64,work_grant:u64)->Self{Self{english:lexical_knowledge::Bank::new(memory/2),foreign:interlingual_bank::Bank::new(memory/2),cache:BTreeMap::new(),memory,work:usize::try_from(work_grant.min(memory/128)).unwrap_or(usize::MAX),cache_bytes:0}}
 fn inventory(&mut self,language:&str,t:&Token,c:&AtomicBool)->Result<Option<Lexical>,String>{
  let key=(language.to_owned(),t.raw.clone(),t.pos.clone());if let Some(v)=self.cache.get(&key){return Ok(Some(v.clone()));}if self.cache_bytes>=self.memory/16{return Ok(None);}let part=match t.pos.as_str(){"VERB"=>"v","NOUN"=>"n","ADJ"=>"a","ADV"=>"r",_=>return Ok(None)};
  if self.memory/2<lexical_knowledge::minimum_verification_memory()?{return Ok(None);}let Some(m)=model(language,self.memory)?else{return Ok(None);};let learned=m.semantic.as_ref().map(|space|space.lemmas(&t.raw)).unwrap_or_default();let mut forms=learned.into_iter().collect::<BTreeSet<_>>();if forms.is_empty(){forms.insert(t.raw.clone());}let mut senses=BTreeSet::new();let mut complete=true;
  for form in &forms{stop(c)?;let result=if language=="en"||language=="auto"{self.english.original_candidates(form,part,c).map(|v|v.into_keys().collect::<BTreeSet<_>>())}else{{let evidence=self.foreign.source_lemma_evidence(language,form,Some(t.pos.as_str()),c);match evidence{Ok(r)=>{complete&=r["originalUnmappedSourceSenseRows"].as_array().is_some_and(Vec::is_empty);self.foreign.english_senses(language,form,Some(t.pos.as_str()),c).map(|v|v.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect())},Err(e)=>Err(e)}}};match result{Ok(v)=>senses.extend(v),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SOURCE")=>return Ok(None),Err(e)=>return Err(e)}}
  let value=Lexical{forms,senses,complete};let cost=value.forms.iter().chain(value.senses.iter()).map(|x|x.len()as u64+64).sum::<u64>().saturating_add(256);if self.cache_bytes.saturating_add(cost)<=self.memory/16{self.cache_bytes+=cost;self.cache.insert(key,value.clone());}Ok(Some(value))
 }
 fn lexical(&mut self,a:&Token,al:&str,b:&Token,bl:&str,positive_class_scope:bool,c:&AtomicBool)->Result<Option<Value>,String>{
  // Structural operators, quantity, pronouns and modifiers can never be
  // deleted or accepted by distributional similarity. Equal roles do not
  // by themselves make different modal or negative tokens equivalent.
  if a.pos!=b.pos||a.role!=b.role||a.features!=b.features{return Ok(None);}
  let binder=a.article.as_ref().map(|(x,_)|x.as_str());let other=b.article.as_ref().map(|(x,_)|x.as_str());let class_binding=binder==Some("indefinite")&&a.pos=="NOUN"&&matches!(a.role.as_str(),"nsubj"|"obj"|"iobj"|"obl");if !class_binding&&binder!=other{return Ok(None);}if class_binding&&!matches!(other,Some("indefinite"|"definite")){return Ok(None);}
  let exact=a.raw==b.raw&&(al==bl||a.pos=="PROPN"||a.pos=="NUM")&&binder==other;let mut proof=json!({"sourceOriginalSpan":a.span,"questionOriginalSpan":b.span,"sourceSurface":a.raw,"questionSurface":b.raw,"role":a.role,"partOfSpeech":a.pos,"preservedScopeFeatures":a.features,"originalSourceArticleBinder":a.article,"originalQuestionArticleBinder":b.article,"sourceClassVariableBinding":class_binding});
  if exact{proof["basis"]=json!("identical-original-role-token");return Ok(Some(proof));}if class_binding&&al==bl&&a.raw==b.raw{proof["basis"]=json!("same-class-source-variable-binding");return Ok(Some(proof));}
  if !matches!(a.pos.as_str(),"NOUN"|"VERB"|"ADJ"|"ADV"){return Ok(None);}let Some(x)=self.inventory(al,a,c)?else{return Ok(None);};let Some(y)=self.inventory(bl,b,c)?else{return Ok(None);};
  // A single, independently recorded common lemma is a source morphology
  // witness, not a learned distributional similarity. For different lemmas
  // or languages only a uniquely shared original concept is admitted.
  if al==bl&&x.forms.len()==1&&x.forms==y.forms{proof["basis"]=json!("unique-original-learned-lemma");proof["actualCommonLemma"]=json!(x.forms);return Ok(Some(proof));}
  if x.complete&&y.complete&&x.senses.len()==1&&x.senses==y.senses{proof["basis"]=json!("unique-original-source-concept");proof["actualSharedOriginalConceptIds"]=json!(x.senses);proof["sourceSenseIdentityNotWorldEntityIdentity"]=json!(true);return Ok(Some(proof));}
  // Directional subsumption is allowed only for a source-declared
  // indefinite class slot in a positive scope. The actual question class
  // must be a narrower original class across every source sense, and the
  // target class must be uniquely identified; never reverse this relation.
  if class_binding&&positive_class_scope&&x.forms.len()==1&&y.forms.len()==1&&x.complete&&y.complete&&x.senses.len()==1&&!y.senses.is_empty(){let target=x.forms.iter().next().unwrap();let actual=y.forms.iter().next().unwrap();let relation=if al=="en"&&bl=="en"{self.english.noun_entailment(actual,target,"",c)}else{self.foreign.noun_entailment(bl,actual,al,target,12,512,c)};let relation=match relation{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SOURCE")=>return Ok(None),Err(e)=>return Err(e)};if relation["allOriginalSensesCovered"]==true||relation["allOriginalSourceSensesCovered"]==true&&relation["targetOriginalSenseMappingComplete"]==true{proof["basis"]=json!("original-directional-class-subsumption");proof["actualQuestionClassEntailsSourceClass"]=relation;proof["polarityLicensedClassRestriction"]=json!(true);return Ok(Some(proof));}}
  Ok(None)
 }
 fn pair(&mut self,a:&Graph,ai:u64,al:&str,b:&Graph,bi:u64,bl:&str,c:&AtomicBool,memo:&mut BTreeMap<(u64,u64),Option<Vec<Value>>>)->Result<Option<Vec<Value>>,String>{
  stop(c)?;if let Some(v)=memo.get(&(ai,bi)){return Ok(v.clone());}if self.work==0{return Ok(None);}self.work-=1;let at=&a.tokens[&ai];let bt=&b.tokens[&bi];if at.children.len()!=bt.children.len(){return Ok(None);}let Some(proof)=self.lexical(at,al,bt,bl,a.positive_class_scope&&b.positive_class_scope,c)?else{memo.insert((ai,bi),None);return Ok(None);};
  let mut edges=Vec::new();for &x in &at.children{let mut choices=Vec::new();for (j,&y) in bt.children.iter().enumerate(){if let Some(p)=self.pair(a,x,al,b,y,bl,c,memo)?{choices.push((j,p));}}if choices.is_empty(){memo.insert((ai,bi),None);return Ok(None);}edges.push(choices);}
  // A single global assignment of subtrees is necessary. Greedy independent
  // token overlaps would incorrectly swap modifiers or argument identities.
  edges.sort_by_key(Vec::len);let mut assignments=Vec::new();assign(&edges,0,&mut BTreeSet::new(),&mut vec![],&mut assignments,&mut self.work);if assignments.len()!=1||self.work==0{memo.insert((ai,bi),None);return Ok(None);}let mut result=vec![proof];result.extend(assignments.remove(0));memo.insert((ai,bi),Some(result.clone()));Ok(Some(result))
 }
 pub(super) fn compare(&mut self,source:&Value,source_language:&str,question:&Value,question_language:&str,c:&AtomicBool)->Result<Option<Value>,String>{
  let Some(a)=graph(source)else{return Ok(None);};let Some(b)=graph(question)else{return Ok(None);};if a.tokens.len()!=b.tokens.len(){return Ok(None);}let Some(proof)=self.pair(&a,a.root,source_language,&b,b.root,question_language,c,&mut BTreeMap::new())?else{return Ok(None);};if proof.len()!=a.tokens.len(){return Ok(None);}let exact=proof.iter().all(|r|r["basis"]=="identical-original-role-token");Ok(Some(json!({"schema":"asterion.control.source-guard-structural-semantic-alignment/1","sourceLanguage":source_language,"questionLanguage":question_language,"actualUniqueRootedRoleAssignment":proof,"exactOriginalTokensOnly":exact,"completeOriginalRoleCoverage":true,"originalQuantifierPolarityAndModalTokensPreserved":true,"hypotheticalCompatibilityOnly":true,"worldEntityIdentityEstablished":false,"worldFactsAsserted":false})))
 }
}
fn assign(edges:&[Vec<(usize,Vec<Value>)>],i:usize,used:&mut BTreeSet<usize>,current:&mut Vec<Value>,found:&mut Vec<Vec<Value>>,work:&mut usize){
 if found.len()>=2||*work==0{return;}*work-=1;if i==edges.len(){found.push(current.clone());return;}for (j,p) in &edges[i]{if !used.insert(*j){continue;}let start=current.len();current.extend(p.iter().cloned());assign(edges,i+1,used,current,found,work);current.truncate(start);used.remove(j);if found.len()>=2||*work==0{return;}}
}

/// An attributed consequence may supply a further hypothetical premise only
/// when the complete original clause has an independently declared subject,
/// rooted coverage and no unresolved local modality/quantifier/coordination.
/// Normative requirements remain outcomes, never fabricated achieved events.
pub(super) fn propagatable(clause:&Value)->bool{let Some(g)=graph(clause)else{return false;};clause["explicitSubject"]==true&&g.tokens.values().all(|t|!(t.pos=="AUX"&&t.role!="cop")&&!matches!(t.pos.as_str(),"PART"|"SCONJ")&&!t.features.iter().any(|f|f=="Polarity=Neg"||f=="PronType=Tot"||f=="PronType=Neg"))&&clause["localOperatorWitnesses"].as_array().is_some_and(|rows|rows.iter().all(|r|r["candidateOperatorFamilies"].as_array().is_some_and(|f|f.iter().all(|x|matches!(x.as_str(),Some("indefinite-quantifier-or-reference"))||x=="modal-or-auxiliary"&&r["originalOperator"]["predictedDependencyRole"]=="cop"))))}

/// Exact source-opposed consequences. This is intentionally a complete
/// structure comparison after removing one independently witnessed local
/// predicate negation, not a string test for words such as “not”.
fn polarity_signature(clause:&Value)->Option<(Value,bool)>{
 let mut g=graph(clause)?;let mut negative=None;for operator in clause["localOperatorWitnesses"].as_array()?{let families=operator["candidateOperatorFamilies"].as_array()?;if families.iter().any(|f|matches!(f.as_str(),Some("negative-quantifier"|"universal-quantifier"))){return None;}if families.iter().any(|f|f=="negative-polarity"){if operator["scopeKindCandidate"]!="predicate-or-auxiliary"&&operator["originalOperator"]["tokenId"].as_u64()!=Some(g.root){return None;}if negative.replace(operator["originalOperator"]["tokenId"].as_u64()?).is_some(){return None;}}}
 if let Some(id)=negative{if id==g.root{g.tokens.get_mut(&id)?.features.retain(|v|v!="Polarity=Neg");}else{if !g.tokens.get(&id)?.children.is_empty(){return None;}let parent=g.tokens.iter().find(|(_,t)|t.children.contains(&id)).map(|(&id,_)|id)?;if parent!=g.root&&g.tokens.get(&parent)?.role!="cop"{return None;}g.tokens.get_mut(&parent)?.children.retain(|x|*x!=id);g.tokens.remove(&id);}}
 fn tree(g:&Graph,id:u64)->Option<Value>{let t=g.tokens.get(&id)?;if t.features.iter().any(|x|x=="Polarity=Neg"){return None;}let mut children=t.children.iter().map(|&id|tree(g,id)).collect::<Option<Vec<_>>>()?;children.sort_by_key(Value::to_string);Some(json!([t.role,t.pos,t.raw,t.features,t.article.as_ref().map(|(kind,_)|kind),children]))}
 Some((tree(&g,g.root)?,negative.is_some()))
}
pub(super) fn opposite_exact(source:&Value,other:&Value)->bool{match(polarity_signature(source),polarity_signature(other)){(Some((a,x)),Some((b,y)))=>a==b&&x!=y,_=>false}}
