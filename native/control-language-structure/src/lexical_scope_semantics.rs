//! Source-derived semantic force for lexical predicates. Semantic categories
//! are anchored to original dictionary concepts; surface forms, inflection,
//! interlingual mappings and directed original concept paths are distinct
//! evidence. Grammar must still establish the scope and argument roles.
//! This is not a keyword classifier and never promotes modality to facts.
use crate::{StructureModel,lexical_knowledge,interlingual_bank};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};

const MAX_SENSES:usize=24;
const MAX_CONCEPTS:usize=96;
const SCHEMA:&str="asterion.control.original-lexical-scope-semantics/1";
#[derive(Clone,Default)]
struct Inventory{ids:BTreeSet<String>,unmapped:bool}
pub struct Bank{
 english:lexical_knowledge::Bank,
 foreign:interlingual_bank::Bank,
 anchors:BTreeMap<(String,String),BTreeSet<String>>,
 forms:BTreeMap<(String,String,String),Inventory>,
 concepts:BTreeMap<String,Value>,
 remaining:u64,
}
impl Bank{
 pub fn new(memory:u64,work:u64)->Self{
  Self{english:lexical_knowledge::Bank::new(memory/3),foreign:interlingual_bank::Bank::new(memory/3),anchors:BTreeMap::new(),forms:BTreeMap::new(),concepts:BTreeMap::new(),remaining:work.min(1024)}
 }
 pub fn banks_mut(&mut self)->(&mut lexical_knowledge::Bank,&mut interlingual_bank::Bank){(&mut self.english,&mut self.foreign)}
 pub fn original_source_senses(&mut self,language:&str,form:&str,part:&str,c:&AtomicBool)->Result<BTreeSet<String>,String>{Ok(self.inventory(language,form,part,c)?.ids)}
 fn tick(&mut self,c:&AtomicBool)->Result<bool,String>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original lexical scope semantics".into());}if self.remaining==0{return Ok(false);}self.remaining-=1;Ok(true)}
 fn inventory(&mut self,language:&str,form:&str,part:&str,c:&AtomicBool)->Result<Inventory,String>{
  let key=(language.to_owned(),form.to_owned(),part.to_owned());if let Some(row)=self.forms.get(&key){return Ok(row.clone());}if self.forms.len()>=128||!self.tick(c)?{return Ok(Inventory{unmapped:true,..Inventory::default()});}
  let result=if language=="en"{Inventory{ids:self.english.original_candidates(form,part,c)?.into_keys().collect(),unmapped:false}}
  else{let upos=match part{"a"=>"ADJ","v"=>"VERB","r"=>"ADV",_=>"NOUN"};let original=self.foreign.source_lemma_evidence(language,form,Some(upos),c)?;let ids=self.foreign.english_senses(language,form,Some(upos),c)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect();
   Inventory{ids,unmapped:original["originalUnmappedSourceSenseRows"].as_array().is_some_and(|v|!v.is_empty())}};
  self.forms.insert(key,result.clone());Ok(result)
 }
 fn concept(&mut self,id:&str,c:&AtomicBool)->Result<Option<Value>,String>{if let Some(r)=self.concepts.get(id){return Ok(Some(r.clone()));}if self.concepts.len()>=MAX_CONCEPTS||!self.tick(c)?{return Ok(None);}let row=self.english.original_concept(id,c)?;if let Some(r)=&row{self.concepts.insert(id.to_owned(),r.clone());}Ok(row)}
 fn anchors(&mut self,category:&str,part:&str,c:&AtomicBool)->Result<BTreeSet<String>,String>{
  let key=(category.to_owned(),part.to_owned());if let Some(v)=self.anchors.get(&key){return Ok(v.clone());}
  // Category names are the semantic primitives used by the shared logic,
  // not a table of expected user utterances. All lexical alternatives
  // are obtained from the independently pinned original dictionary.
  let words:&[&str]=match(category,part){
   ("necessity","a")=>&["necessary","required","mandatory","obligatory","essential"],("necessity","v")=>&["require","necessitate"],("necessity","n")=>&["requirement","necessity"],
   ("optionality","a")=>&["optional","discretionary","elective"],("optionality","n")=>&["option"],
   ("permission","a")=>&["permissible","allowed","authorized"],("permission","v")=>&["permit","authorize","allow"],("permission","n")=>&["permission","authorization"],
   ("prohibition","a")=>&["forbidden","prohibited","impermissible"],("prohibition","v")=>&["prohibit","forbid"],("prohibition","n")=>&["prohibition"],
   ("capacity","a")=>&["capable","able"],("capacity","n")=>&["ability","capacity"],
   ("possibility","a")=>&["possible","feasible"],("possibility","n")=>&["possibility"],
   ("impossibility","a")=>&["impossible","infeasible"],("impossibility","n")=>&["impossibility"],
   ("state-continuity","v")=>&["remain","stay","continue","persist"],
   ("intention","v")=>&["intend","plan"],("intention","n")=>&["intention"],
   ("expectation","v")=>&["expect","anticipate"],("expectation","n")=>&["expectation"],
   ("communication","v")=>&["assert","report","say"],("communication","n")=>&["assertion","report"],
   ("belief","v")=>&["believe","suppose"],("belief","n")=>&["belief"],
   ("explanation","v")=>&["explain","justify"],("explanation","n")=>&["explanation","reason"],
   ("consequence","v")=>&["entail","imply","follow"],("consequence","n")=>&["consequence","implication"],
   ("possession","v")=>&["have","possess","hold"],("absence","v")=>&["lack"],("availability","a")=>&["available","present"],("absence","a")=>&["absent","unavailable","missing"],
   ("verification","v")=>&["verify","confirm","validate"],("verification","a")=>&["true","correct","valid"],("verification","n")=>&["verification","confirmation"],
   _=>&[]
  };
  let mut ids=BTreeSet::new();for word in words{ids.extend(self.inventory("en",word,part,c)?.ids);}
  self.anchors.insert(key,ids.clone());Ok(ids)
 }
 /// Directed original concept ancestry, with exact sense identities.
 /// Adjective similarity is only a candidate, not an entailment.
 fn paths(&mut self,start:&str,part:&str,anchors:&BTreeSet<String>,c:&AtomicBool)->Result<Vec<Value>,String>{
  if anchors.contains(start){return Ok(vec![json!({"actualOriginalConceptPath":[start],"relation":"identical-original-synset","directionalEntailment":true})]);}
  let mut queue=VecDeque::from([(start.to_owned(),vec![start.to_owned()],vec![])]);let mut visited=BTreeSet::new();let mut out=vec![];
  while let Some((id,path,relations))=queue.pop_front(){if !visited.insert(id.clone()){continue;}if visited.len()>24||path.len()>4||self.remaining==0{break;}
   if anchors.contains(&id){out.push(json!({"actualOriginalConceptPath":path,"actualSourceRelationPath":relations,"relation":"original-concept-ancestry","directionalEntailment":relations.iter().all(|r:&String|r=="hypernym"||r=="instance_hypernym")}));if out.len()>=3{break;}continue;}
   if path.len()==4{continue;}let Some(record)=self.concept(&id,c)?else{continue;};
   let keys=if matches!(part,"v"|"n"){&["hypernym","instance_hypernym"][..]}else{&["similar"][..]};
   for k in keys{for next in record["originalSynset"][*k].as_array().into_iter().flatten().filter_map(Value::as_str).take(16){if !visited.contains(next){let mut p=path.clone();p.push(next.into());let mut r=relations.clone();r.push((*k).into());queue.push_back((next.into(),p,r));}}}
  }
  Ok(out)
 }
 /// A whole original lexical predicate is acquired before categorization.
 /// Unknown/unmapped senses remain in the receipt. Callers must combine this
 /// result with actual local clause/operator position and independent parse.
 pub fn categories(&mut self,model:&StructureModel,node:&Value,requested:&[&str],cancel:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
  let surface=node["surface"].as_str().unwrap_or("").to_lowercase();if surface.is_empty()||surface.len()>128{return Ok(BTreeMap::new());}
  let parts:&[&str]=match node["partOfSpeech"].as_str(){Some("VERB")=>&["v","a"],Some("ADJ")=>&["a","v"],Some("NOUN")=>&["n"],Some("ADV")=>&["r"],_=>return Ok(BTreeMap::new())};
  let mut forms=BTreeSet::from([surface.clone()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(&surface));}if forms.len()>8{return Ok(BTreeMap::new());}
  let mut result=BTreeMap::<String,Value>::new();
  for part in parts{
   let mut inventory=BTreeMap::<String,BTreeSet<String>>::new();let mut incomplete=false;
   for form in &forms{let source=self.inventory(&model.language,form,part,cancel)?;incomplete|=source.unmapped;for sense in source.ids{inventory.entry(sense).or_default().insert(form.clone());}}
   if inventory.is_empty()||inventory.len()>MAX_SENSES{continue;}
   let mut categories=BTreeMap::<String,Vec<Value>>::new();let mut covered=BTreeMap::<String,BTreeSet<String>>::new();
   for category in requested{let anchor=self.anchors(category,part,cancel)?;if anchor.is_empty(){continue;}
    for(sense,lemmas)in &inventory{
     let paths=self.paths(sense,part,&anchor,cancel)?;if paths.is_empty(){continue;}
     let exact=paths.iter().any(|r|r["relation"]=="identical-original-synset");let direction=paths.iter().any(|r|r["directionalEntailment"]==true);
     covered.entry((*category).into()).or_default().insert(sense.clone());
     categories.entry((*category).into()).or_default().push(json!({"actualOriginalSourceSense":sense,"actualOriginalLemmaForms":lemmas,"actualOriginalConceptPaths":paths,"exactSharedConcept":exact,"directionalConceptEntailment":direction}));
    }
   }
   for(category,rows)in categories{let coverage=&covered[&category];let mut row=json!({"schema":SCHEMA,"semanticOperatorCandidate":category,"originalLexicalLemma":surface,"originalPredicateSourceSpan":node["byteSpan"],"sourceGrammaticalRole":node["relation"],"sourceLexicalCategory":part,"sourceLanguage":model.language,"originalModalConceptSynsets":coverage,"actualOriginalScopeConceptEvidence":rows,"actualSourceSenseInventory":inventory.keys().collect::<Vec<_>>(),"unmappedSourceSenseOrBoundedLookup":incomplete||self.remaining==0,"allOriginalSourceSensesCovered":!incomplete&&self.remaining>0&&coverage.len()==inventory.len(),"grammaticalScopeNotEstablished":true,"externalEffectsAuthorized":false});
    if let Some(old)=result.remove(&category){let mut alternatives=old["actualOriginalPartAlternatives"].as_array().cloned().unwrap_or_else(||vec![old]);alternatives.push(row.clone());row["actualOriginalPartAlternatives"]=json!(alternatives);}
    result.insert(category,row);
   }
  }
  Ok(result)
 }
}

fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn role(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn original_span(n:&Value,text:&str,offset:u64)->Option<Value>{let a=n["byteSpan"][0].as_u64()?;let b=n["byteSpan"][1].as_u64()?;if a>=b||text.get(a as usize..b as usize)!=n["surface"].as_str(){return None;}Some(json!([a.checked_add(offset)?,b.checked_add(offset)?]))}
fn local_negation(nodes:&[Value],root:u64,language:&str,text:&str,offset:u64)->Vec<Value>{
 let mut heads=BTreeSet::from([root]);heads.extend(nodes.iter().filter(|n|n["head"].as_u64()==Some(root)&&role(n)=="aux").filter_map(id));
 nodes.iter().filter(|n|{
  let on_head=id(n).is_some_and(|v|heads.contains(&v));let attached=n["head"].as_u64().is_some_and(|v|heads.contains(&v))&&matches!(role(n),"advmod"|"neg"|"part");
  let w=n["surface"].as_str().unwrap_or("").to_lowercase();let tag=n["tag"].as_str().unwrap_or("");
  (on_head||attached)&&(tag.contains("Polarity=Neg")||matches!((language,w.as_str()),("en","not"|"n't")|("fr","ne"|"n’"|"n'"|"pas")|("de","nicht")))
 }).map(|n|json!({"actualOriginalNegativeToken":n,"actualOriginalByteSpan":original_span(n,text,offset),"actualLocalPredicateScope":true,"negativeConcordNotParity":true})).collect()
}
fn descendant(nodes:&[Value],root:u64)->Option<BTreeSet<u64>>{let mut result=BTreeSet::from([root]);for _ in 0..24{let old=result.clone();result.extend(nodes.iter().filter(|n|n["head"].as_u64().is_some_and(|v|old.contains(&v))).filter_map(id));if old==result{return Some(result);}if result.len()>96{return None;}}None}
/// Project complete original lexical matrix/complement scope before
/// independent semantic admission. Object-control vs subject-control are
/// alternatives determined by the actual grammar, not English word order.
/// The same representation serves ordinary dialogue and source documents.
pub fn project(model:&StructureModel,graph:&Value,text:&str,offset:u64,bank:&mut Bank,c:&AtomicBool)->Result<Vec<Value>,String>{
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};if nodes.is_empty()||nodes.len()>96||nodes.iter().any(|n|original_span(n,text,offset).is_none()){return Ok(vec![]);}
 let scope=crate::conceptual_roles::structural_scope(model,graph,text,offset)?;
 let mut rows=vec![];
 let requested=["necessity","optionality","permission","prohibition","capacity","possibility","impossibility","intention","expectation","communication","belief"];
 for edge in scope["scopeEdges"].as_array().into_iter().flatten().filter(|v|matches!(v["actualPredictedAttachment"].as_str(),Some("ccomp"|"xcomp"|"csubj"))){
  let Some(parent)=edge["parentClauseTokenId"].as_u64()else{continue;};let Some(child)=edge["childClauseTokenId"].as_u64()else{continue;};
  let Some(matrix)=nodes.iter().find(|n|id(n)==Some(parent))else{continue;};if !matches!(matrix["partOfSpeech"].as_str(),Some("VERB"|"ADJ"|"NOUN")){continue;}
  let Some(matrix_clause)=scope["clauses"].as_array().into_iter().flatten().find(|r|r["clauseTokenId"].as_u64()==Some(parent))else{continue;};
  let Some(content_clause)=scope["clauses"].as_array().into_iter().flatten().find(|r|r["clauseTokenId"].as_u64()==Some(child))else{continue;};
  let categories=bank.categories(model,matrix,&requested,c)?;if categories.is_empty(){continue;}
  let Some(content_ids)=descendant(nodes,child)else{continue;};let owned=matrix_clause["ownedSourceTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
  let mut controls=vec![];
  if content_clause["hasIndependentSubject"]!=true&&edge["actualPredictedAttachment"]=="xcomp"{
   for candidate in content_clause["possibleImplicitControllerSourceRoles"].as_array().into_iter().flatten(){let Some(controller)=candidate["tokenId"].as_u64()else{continue;};let Some(ids)=descendant(nodes,controller)else{continue;};if !ids.is_subset(&owned){continue;}
    if nodes.iter().filter(|n|id(n).is_some_and(|v|ids.contains(&v))).any(|n|matches!(role(n),"acl"|"advcl"|"ccomp"|"xcomp")||n["tag"].as_str().is_some_and(|t|t.contains("PronType=Tot")||t.contains("PronType=Neg"))){continue;}
    controls.push(json!({"originalControllerRole":candidate,"actualOriginalControllerTokenIds":ids,"controllerNotSelectedByLexicalClass":true}));
   }
  }
  let matrix_negative=local_negation(nodes,parent,&model.language,text,offset);let content_negative=local_negation(nodes,child,&model.language,text,offset);
  let mut markers=vec![];for m in edge["originalOperatorMarkers"].as_array().into_iter().flatten(){markers.push(m.clone());}
  // The actual matrix subject, recipients, conditions and embedded
  // content all remain distinct, including unadmitted subordinate scopes.
  rows.push(json!({"schema":"asterion.control.original-lexical-clausal-scope/1","originalSourceLanguage":model.language,"originalStructureRevision":model.revision,"originalMatrixPredicate":matrix,"matrixPredicateByteSpan":original_span(matrix,text,offset),"matrixClauseId":parent,"embeddedClauseId":child,"actualOriginalAttachment":edge["actualPredictedAttachment"],"actualOriginalLexicalScopeCandidates":categories,"actualOriginalMatrixRoleScope":matrix_clause,"actualOriginalEmbeddedRoleScope":content_clause,"originalMatrixTokenIds":owned,"originalContentTokenIds":content_ids,"actualOriginalComplementMarkers":markers,"actualPotentialSubjectControllers":controls,"actualOriginalMatrixNegation":matrix_negative,"actualOriginalContentNegation":content_negative,"actualOriginalNominalNegativeQuantifier":nodes.iter().filter(|n|id(n).is_some_and(|v|owned.contains(&v))&&n["tag"].as_str().is_some_and(|t|t.contains("PronType=Neg"))).collect::<Vec<_>>(),"contentHasIndependentSubject":content_clause["hasIndependentSubject"],"originalScopeGraph":scope,"sourceAttributionNotOccurrence":true,"externalEffectsAuthorized":false}));
  if rows.len()>=8{break;}
 }
 // A lexical matrix may also govern a nominal prerequisite or
 // permission object. This is an attributed dependency, not an event.
 if rows.is_empty(){for matrix in nodes.iter().filter(|n|n["head"]==0&&matches!(n["partOfSpeech"].as_str(),Some("VERB"|"ADJ"|"NOUN"))){
  let Some(parent)=id(matrix)else{continue;};let Some(clause)=scope["clauses"].as_array().into_iter().flatten().find(|r|r["clauseTokenId"].as_u64()==Some(parent))else{continue;};
  let direct=clause["argumentRoleWitnesses"].as_array().into_iter().flatten().collect::<Vec<_>>();
  let subjects=direct.iter().filter(|r|r["actualRoleHead"]["predictedDependencyRole"]=="nsubj"&&r["independentEmbeddedClause"]!=true).collect::<Vec<_>>();
  let predicative=nodes.iter().any(|n|n["head"].as_u64()==Some(parent)&&(role(n)=="cop"||n["relation"]=="aux:pass"));
  let objects=direct.iter().filter(|r|r["independentEmbeddedClause"]!=true&&(r["actualRoleHead"]["predictedDependencyRole"]=="obj"||predicative&&r["actualRoleHead"]["predictedDependencyRole"].as_str().is_some_and(|v|v.starts_with("obl")||v.starts_with("nmod")))).collect::<Vec<_>>();
  let [subject]=subjects.as_slice()else{continue;};if !predicative&&objects.len()!=1||predicative&&objects.len()>1{continue;}
  let object=objects.first().copied();let content_root=object.and_then(|r|r["actualRoleHead"]["tokenId"].as_u64()).or_else(||subject["actualRoleHead"]["tokenId"].as_u64());let Some(content_root)=content_root else{continue;};let Some(content_ids)=descendant(nodes,content_root)else{continue;};
  let categories=bank.categories(model,matrix,&["necessity","optionality","permission","prohibition","intention","expectation","capacity","possibility","impossibility"],c)?;if categories.is_empty(){continue;}
  let owned=clause["ownedSourceTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
  let negatives=local_negation(nodes,parent,&model.language,text,offset);
  rows.push(json!({"schema":"asterion.control.original-lexical-nominal-scope/1","originalSourceLanguage":model.language,"originalStructureRevision":model.revision,"originalMatrixPredicate":matrix,"matrixPredicateByteSpan":original_span(matrix,text,offset),"matrixClauseId":parent,"embeddedClauseId":Value::Null,"actualOriginalAttachment":if predicative{"predicative-nominal"}else{"nominal-object"},"actualOriginalLexicalScopeCandidates":categories,"actualOriginalMatrixRoleScope":clause,"actualOriginalNominalSubjectRole":subject,"actualOriginalNominalObjectRole":object,"originalMatrixTokenIds":owned,"originalContentTokenIds":content_ids,"actualOriginalMatrixNegation":negatives,"actualOriginalContentNegation":[],"actualOriginalNominalNegativeQuantifier":nodes.iter().filter(|n|id(n).is_some_and(|v|owned.contains(&v))&&n["tag"].as_str().is_some_and(|t|t.contains("PronType=Neg"))).collect::<Vec<_>>(),"originalScopeGraph":scope,"sourceAttributionNotOccurrence":true,"externalEffectsAuthorized":false}));
 }}
 Ok(rows)
}

/// Distinguish a specific original synset force from its broader concept
/// ancestry. A broader category reached only through the very same sense is
/// not a conflicting grammatical interpretation. A different original sense
/// or different exact operator family remains an independent candidate.
pub fn force_candidates(rows:&BTreeMap<String,Value>,allowed:&[&str])->Vec<String>{
 fn senses(row:&Value,exact:bool)->BTreeSet<String>{
  let mut out=BTreeSet::new();let parts=row["actualOriginalPartAlternatives"].as_array().cloned().unwrap_or_else(||vec![row.clone()]);
  for part in parts{for sense in part["actualOriginalScopeConceptEvidence"].as_array().into_iter().flatten(){if !exact||sense["exactSharedConcept"]==true{if let Some(id)=sense["actualOriginalSourceSense"].as_str(){out.insert(id.to_owned());}}}}
  out
 }
 let exact=rows.iter().filter(|(k,_)|allowed.contains(&k.as_str())).flat_map(|(_,r)|senses(r,true)).collect::<BTreeSet<_>>();
 let mut out=vec![];
 for(k,row)in rows{if !allowed.contains(&k.as_str()){continue;}let direct=senses(row,true);let all=senses(row,false);
  if !direct.is_empty()||exact.is_empty()||!all.is_subset(&exact){out.push(k.clone());}
 }
 out
}

impl Bank{
 /// Exact source inventory for a nominal component; no mapped sense is
 /// treated as exhaustive when the original interlingual source was partial.
 pub fn nominal_component_evidence(&mut self,model:&StructureModel,raw:&str,pos:&str,c:&AtomicBool)->Result<Value,String>{
  let part=match pos{"NOUN"=>"n","ADJ"=>"a","VERB"=>"v","ADV"=>"r",_=>return Ok(Value::Null)};let raw=raw.to_lowercase();let mut forms=BTreeSet::from([raw.clone()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(&raw));}if forms.len()>6{return Ok(Value::Null);}
  let mut senses=BTreeSet::new();let mut incomplete=false;let mut attested=BTreeSet::new();for form in forms{let row=self.inventory(&model.language,&form,part,c)?;incomplete|=row.unmapped;if !row.ids.is_empty(){attested.insert(form);senses.extend(row.ids);}}
  Ok(json!({"actualOriginalLemmaForms":attested,"actualOriginalSemanticConcepts":senses,"completeOriginalSourceSenseMapping":!incomplete&&self.remaining>0&&!senses.is_empty(),"sourceLanguage":model.language,"lexicalConceptNotWorldEntityIdentity":true}))
 }
}
