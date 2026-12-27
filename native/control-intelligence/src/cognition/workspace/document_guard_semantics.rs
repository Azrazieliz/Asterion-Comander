//! Source-qualified, order-independent clause-role equivalence. A source
//! condition is matched against an actual hypothetical premise by its rooted
//! dependency tree, not a bag of shared words. The proof does not identify a
//! real-world participant or assert that the hypothetical premise occurred.
use super::*;
use control_language_structure::{StructureModel,lexical_knowledge,interlingual_bank};
#[derive(Clone)]struct Token{raw:String,pos:String,role:String,features:Vec<String>,span:Value,children:Vec<u64>}
struct Graph{root:u64,tokens:BTreeMap<u64,Token>}
fn significant_features(tag:&str)->Vec<String>{
 let mut rows=tag.split('|').filter(|v|v.contains('=')&&matches!(v.split('=').next(),Some("Polarity"|"PronType"|"Poss"|"NumType"|"Number"|"Person"|"Tense"|"Aspect"|"Mood"|"Voice"|"Degree"|"VerbForm"))).map(str::to_owned).collect::<Vec<_>>();rows.sort();rows
}
fn graph(clause:&Value)->Option<Graph>{
 let rows=clause["originalContentTokenWitnesses"].as_array()?;if rows.is_empty()||rows.len()>40||clause["unresolvedDeicticReference"]!=false{return None;}
 let root_span=&clause["originalPredicate"]["originalSpan"];let mut tokens=BTreeMap::new();let mut parents=BTreeMap::new();let mut root=None;
 for r in rows{let id=r["originalTokenId"].as_u64()?;let parent=r["originalParentTokenId"].as_u64()?;let mut role=r["role"].as_str()?.to_owned();if &r["originalSpan"]==root_span{if root.replace(id).is_some(){return None;}role="predicate".into();}
  let t=Token{raw:r["surface"].as_str()?.to_owned(),pos:r["originalPartOfSpeech"].as_str()?.to_owned(),role,features:significant_features(r["originalMorphology"].as_str()?),span:r["originalSpan"].clone(),children:Vec::new()};if tokens.insert(id,t).is_some(){return None;}parents.insert(id,parent);
 }
 let root=root?;for (&id,&parent) in &parents{if id==root{continue;}tokens.get_mut(&parent)?.children.push(id);}
 let mut seen=BTreeSet::new();let mut stack=vec![root];while let Some(id)=stack.pop(){if !seen.insert(id){return None;}stack.extend(tokens.get(&id)?.children.iter().copied());}if seen.len()!=tokens.len(){return None;}Some(Graph{root,tokens})
}
fn model(language:&str,memory:u64)->Result<Option<&'static StructureModel>,String>{match language{"en"|"auto"=>Ok(Some(control_language_structure::embedded::model(memory)?)),"fr"|"de"|"ja"=>Ok(control_language_structure::multilingual_pack::get(language,memory)?.map(|p|&p.model)),_=>Ok(None)}}
#[derive(Clone)]struct Lexical{forms:BTreeSet<String>,senses:BTreeSet<String>}
pub(super) struct Aligner{english:lexical_knowledge::Bank,foreign:interlingual_bank::Bank,cache:BTreeMap<(String,String,String),Lexical>,memory:u64,work:usize}
impl Aligner{
 pub(super) fn new(memory:u64)->Self{Self{english:lexical_knowledge::Bank::new(memory/2),foreign:interlingual_bank::Bank::new(memory/2),cache:BTreeMap::new(),memory,work:8192}}
 fn inventory(&mut self,language:&str,t:&Token,c:&AtomicBool)->Result<Option<Lexical>,String>{
  let key=(language.to_owned(),t.raw.clone(),t.pos.clone());if let Some(v)=self.cache.get(&key){return Ok(Some(v.clone()));}if self.cache.len()>=64{return Ok(None);}let part=match t.pos.as_str(){"VERB"=>"v","NOUN"=>"n","ADJ"=>"a","ADV"=>"r",_=>return Ok(None)};
  if self.memory/2<lexical_knowledge::minimum_verification_memory()?{return Ok(None);}let Some(m)=model(language,self.memory)?else{return Ok(None);};let learned=m.semantic.as_ref().map(|space|space.lemmas(&t.raw)).unwrap_or_default();let mut forms=learned.into_iter().collect::<BTreeSet<_>>();if forms.is_empty(){forms.insert(t.raw.clone());}if forms.len()>6{return Ok(None);}let mut senses=BTreeSet::new();
  for form in &forms{stop(c)?;let result=if language=="en"||language=="auto"{self.english.original_candidates(form,part,c).map(|v|v.into_keys().collect::<BTreeSet<_>>())}else{self.foreign.english_senses(language,form,Some(t.pos.as_str()),c).map(|v|v.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect())};match result{Ok(v)=>senses.extend(v),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SOURCE")=>return Ok(None),Err(e)=>return Err(e)}}
  let value=Lexical{forms,senses};self.cache.insert(key,value.clone());Ok(Some(value))
 }
 fn lexical(&mut self,a:&Token,al:&str,b:&Token,bl:&str,c:&AtomicBool)->Result<Option<Value>,String>{
  // Structural operators, quantity, pronouns and modifiers can never be
  // deleted or accepted by distributional similarity. Equal roles do not
  // by themselves make different modal or negative tokens equivalent.
  if a.pos!=b.pos||a.role!=b.role||a.features!=b.features{return Ok(None);}
  let exact=a.raw==b.raw&&(al==bl||a.pos=="PROPN"||a.pos=="NUM");let mut proof=json!({"sourceOriginalSpan":a.span,"questionOriginalSpan":b.span,"sourceSurface":a.raw,"questionSurface":b.raw,"role":a.role,"partOfSpeech":a.pos,"preservedScopeFeatures":a.features});
  if exact{proof["basis"]=json!("identical-original-role-token");return Ok(Some(proof));}
  if !matches!(a.pos.as_str(),"NOUN"|"VERB"|"ADJ"|"ADV"){return Ok(None);}let Some(x)=self.inventory(al,a,c)?else{return Ok(None);};let Some(y)=self.inventory(bl,b,c)?else{return Ok(None);};
  // A single, independently recorded common lemma is a source morphology
  // witness, not a learned distributional similarity. For different lemmas
  // or languages only a uniquely shared original concept is admitted.
  if al==bl&&x.forms.len()==1&&x.forms==y.forms{proof["basis"]=json!("unique-original-learned-lemma");proof["actualCommonLemma"]=json!(x.forms);return Ok(Some(proof));}
  if x.senses.len()==1&&x.senses==y.senses{proof["basis"]=json!("unique-original-source-concept");proof["actualSharedOriginalConceptIds"]=json!(x.senses);proof["sourceSenseIdentityNotWorldEntityIdentity"]=json!(true);return Ok(Some(proof));}
  Ok(None)
 }
 fn pair(&mut self,a:&Graph,ai:u64,al:&str,b:&Graph,bi:u64,bl:&str,c:&AtomicBool,memo:&mut BTreeMap<(u64,u64),Option<Vec<Value>>>)->Result<Option<Vec<Value>>,String>{
  stop(c)?;if let Some(v)=memo.get(&(ai,bi)){return Ok(v.clone());}if self.work==0{return Ok(None);}self.work-=1;let at=&a.tokens[&ai];let bt=&b.tokens[&bi];if at.children.len()!=bt.children.len(){return Ok(None);}let Some(proof)=self.lexical(at,al,bt,bl,c)?else{memo.insert((ai,bi),None);return Ok(None);};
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
