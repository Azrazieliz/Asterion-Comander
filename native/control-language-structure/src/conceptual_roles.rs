//! Source-grounded conceptual abstraction across predicted grammatical roles.
//! Word senses remain alternatives; shared ILI identifies an original lexical
//! concept, not the identity of participants, truth or execution authority.
use crate::{StructureModel,Result,cancelled,hash,lexical_knowledge,interlingual_bank};use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::AtomicBool};
mod scoped_roles;
mod role_domains;
mod scope_meaning;
/// Exact structural scope without expensive lexical retrieval.
pub fn structural_scope(model:&StructureModel,graph:&Value,text:&str,offset:u64)->Result<Value>{scoped_roles::project(model,graph,text,offset)}
pub fn subordinate_marker_candidates(language:&str,marker:&Value,modified:bool)->Vec<&'static str>{scoped_roles::subordinate_candidates(language,marker,modified)}
/// Reopen the original structural scope against acquired lexical and
/// independently source-disjoint operator evidence. Existing static
/// structure remains the exact source contract; this graph contributes
/// alternative pragmatic demands and inter-clause meaning, not authority.
pub fn interpret_structural_scope(model:&StructureModel,graph:&Value,text:&str,offset:u64,memory:u64,c:&AtomicBool)->Result<Value>{
 let mut bank=Lexicon::new(&model.language,memory);let mut scope=structural_scope(model,graph,text,offset)?;let original=scope.clone();scope_meaning::enrich(model,graph,text,offset,&mut scope,&mut bank,c)?;
 // Deferred lexical domains are acquisition results, not known empty
 // meanings. Keep their exact identities so a larger real grant can reopen
 // the omitted scope instead of caching an artificial semantic ceiling.
 scope["actualDeferredOriginalPragmaticLexicalDomains"]=json!(bank.deferred);scope["actualOriginalPragmaticLexicalDomainAcquisitionComplete"]=json!(bank.deferred.is_empty());
 let extent=serde_json::to_vec(&scope).map_err(|e|e.to_string())?.len()as u64;if extent.saturating_mul(8)>memory/2{let mut retained=original;retained["actualScopedPragmaticDemandGraph"]=json!({"schema":"asterion.control.source-scoped-pragmatic-demand-graph/1","actualOriginalSourceSha256":hash(text.as_bytes()),"actualOriginalSourceOffset":offset,"actualNativePragmaticScopeResourceDeferred":true,"actualEstimatedRetainedPragmaticBytes":extent.saturating_mul(8),"meaningEstablished":false,"externalEffectsAuthorized":false});return Ok(retained);}Ok(scope)
}
/// Reconcile the original pragmatic demand candidates with the same shared
/// request-force admission used by the objective executive. Embedded
/// questions may specify content of a parent request but are never treated
/// as independent owner directives merely by question punctuation.
pub fn bind_pragmatic_demands_to_request_force(contract:&mut Value)->Result<()> {scope_meaning::bind_request_force(contract)}

fn part(pos:&str)->Option<&'static str>{match pos{"VERB"|"AUX"=>Some("v"),"NOUN"|"PROPN"=>Some("n"),"ADJ"=>Some("a"),"ADV"=>Some("r"),_=>None}}
fn universal(pos:&str)->&str{match pos{"v"=>"VERB","n"=>"NOUN","a"=>"ADJ","r"=>"ADV",_=>"X"}}
struct Lexicon{english:Option<lexical_knowledge::Bank>,foreign:Option<interlingual_bank::Bank>,cache:BTreeMap<(String,String),Vec<Value>>,queries:usize,phrase_queries:usize,cache_bytes:u64,output_limit:u64,deferred:BTreeSet<(String,String)>}
impl Lexicon{
 fn new(language:&str,memory:u64)->Self{let min=lexical_knowledge::minimum_verification_memory().unwrap_or(u64::MAX);let resident=memory.saturating_mul(3)/4;Self{english:if language=="en"&&resident>=min{Some(lexical_knowledge::Bank::new(resident))}else{None},foreign:if matches!(language,"fr"|"de"|"ja")&&resident-resident/3>=min{Some(interlingual_bank::Bank::new(resident))}else{None},cache:BTreeMap::new(),queries:0,phrase_queries:0,cache_bytes:0,output_limit:memory/4,deferred:BTreeSet::new()}}
 fn concepts(&mut self,language:&str,lemma:&str,pos:&str,c:&AtomicBool)->Result<Vec<Value>>{self.concepts_with_mode(language,lemma,pos,false,c)}
 fn concepts_with_mode(&mut self,language:&str,lemma:&str,pos:&str,phrase:bool,c:&AtomicBool)->Result<Vec<Value>>{
  let key=(lemma.to_owned(),pos.to_owned());if let Some(row)=self.cache.get(&key){return Ok(row.clone());}if self.deferred.contains(&key){return Ok(vec![]);}
  if self.cache_bytes>=self.output_limit{self.deferred.insert(key);return Ok(vec![]);}
  self.queries+=1;if phrase{self.phrase_queries+=1;}
  let acquired=(||->Result<Option<Vec<Value>>>{
   let mut result=vec![];
   if let Some(bank)=&mut self.english{
    let frames=if pos=="v"{bank.original_verb_frame_domains(lemma,c)?}else{BTreeMap::new()};
    for(id,ordinal)in bank.original_candidates(lemma,pos,c)?{cancelled(c)?;if let Some(v)=bank.original_concept(&id,c)?{let s=&v["originalSynset"];result.push(json!({"englishSourceSynset":id,"sharedInterlingualConcept":s["ili"],"sourceSenseOrdinal":ordinal,"sourceLemma":lemma,"partOfSpeech":pos,"originalDirectHypernyms":s["hypernym"],"actualOriginalEnglishConceptMembers":s["members"],"actualOriginalVerbFrameDomain":frames.get(&id),"originalConceptSourceFileSha256":v["originalSynsetFileSha256"],"sourceLexicalConceptNotReferentIdentity":true}));}}
   }else if let Some(bank)=&mut self.foreign{
    let inventory=bank.source_lemma_evidence(language,lemma,Some(universal(pos)),c)?;
    let complete=inventory["originalUnmappedSourceSenseRows"].as_array().is_some_and(Vec::is_empty);
    for v in bank.english_senses(language,lemma,Some(universal(pos)),c)?{result.push(json!({"englishSourceSynset":v["englishSourceSynset"],"sharedInterlingualConcept":v["ili"],"sourceLemma":lemma,"partOfSpeech":pos,"originalForeignSourceRows":v["foreignSourceRows"],"originalDirectHypernyms":v["englishOriginalConcept"]["originalSynset"]["hypernym"],"actualOriginalEnglishConceptMembers":v["englishOriginalConcept"]["originalSynset"]["members"],"originalConceptSourceFileSha256":v["englishOriginalConcept"]["originalSynsetFileSha256"],"originalForeignLexicalSourceSha256":inventory["sourceLexicalDataSha256"],"completeMappedOriginalSenseInventory":complete,"actualOriginalForeignUnmappedSenseInventoryUnavailable":inventory["originalUnmappedSourceSenseRows"].is_null(),"sourceLexicalConceptNotReferentIdentity":true}));}
    if !complete{
     // Retain original unjoined senses as distinct unresolved source
     // alternatives, not silently mapped to another language's concept.
     for v in inventory["originalUnmappedSourceSenseRows"].as_array().into_iter().flatten(){result.push(json!({"sourceLemma":lemma,"partOfSpeech":pos,"unmappedOriginalForeignSense":v,"originalForeignLexicalSourceSha256":inventory["sourceLexicalDataSha256"],"sourceLexicalConceptNotReferentIdentity":true}));}
     if inventory["originalUnmappedSourceSenseRows"].is_null(){result.push(json!({"sourceLemma":lemma,"partOfSpeech":pos,"actualOriginalForeignUnmappedSenseInventoryUnavailable":true,"originalForeignLexicalSourceSha256":inventory["sourceLexicalDataSha256"],"sourceLexicalConceptNotReferentIdentity":true}));}
    }
   }else{return Ok(None);}
   Ok(Some(result))
  })();
  let result=match acquired{Ok(Some(v))=>v,Ok(None)=>{self.deferred.insert(key);return Ok(vec![]);},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SOURCE")=>{self.deferred.insert(key);return Ok(vec![]);},Err(e)=>return Err(e)};
  let size=(serde_json::to_vec(&result).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4).saturating_add(384);
  if self.cache_bytes.saturating_add(size)>self.output_limit{self.deferred.insert(key);return Ok(vec![]);}
  self.cache_bytes+=size;self.cache.insert(key,result.clone());Ok(result)
 }
 fn complete(&self,forms:&BTreeSet<String>,pos:&str)->bool{forms.iter().all(|l|self.cache.get(&(l.clone(),pos.to_owned())).is_some_and(|rows|!rows.iter().any(|r|r["actualOriginalForeignUnmappedSenseInventoryUnavailable"]==true)))}
}
fn span(node:&Value,offset:u64)->Option<Value>{let a=node["byteSpan"][0].as_u64()?.checked_add(offset)?;let b=node["byteSpan"][1].as_u64()?.checked_add(offset)?;Some(json!([a,b]))}
/// Preserve both whole-phrase lexical concepts and the underlying original
/// grammatical composition. A lexicalized compound may have a meaning that
/// cannot be reconstructed by combining its head and modifier senses.
fn phrase_projection(model:&StructureModel,node:&Value,graph:&Value,text:&str,offset:u64,bank:&mut Lexicon,c:&AtomicBool)->Result<Option<Value>>{
 let Some(root)=node["id"].as_u64()else{return Ok(None);};let pos=node["partOfSpeech"].as_str().unwrap_or("");let Some(kind)=part(pos)else{return Ok(None);};let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};let mut ids=BTreeSet::from([root]);
 loop{let before=ids.clone();for n in nodes.iter().filter(|n|n["head"].as_u64().is_some_and(|id|before.contains(&id))){let r=n["relation"].as_str().unwrap_or("");let p=n["partOfSpeech"].as_str().unwrap_or("");let accepted=if kind=="v"{r=="compound:prt"&&matches!(p,"PART"|"ADP"|"ADV")}else{matches!(r,"compound"|"flat"|"fixed"|"amod")&&matches!(p,"NOUN"|"PROPN"|"ADJ"|"ADV")};if accepted{if let Some(id)=n["id"].as_u64(){ids.insert(id);}}}if before==ids{break;}}
 if ids.len()<2{return Ok(None);}let mut members=nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|id|ids.contains(&id))).filter_map(|n|Some((n["byteSpan"][0].as_u64()? as usize,n["byteSpan"][1].as_u64()? as usize,n))).collect::<Vec<_>>();members.sort_by_key(|r|r.0);if members.len()!=ids.len(){return Ok(None);}
 let first=members[0].0;let last=members.last().unwrap().1;let contiguous=members.windows(2).all(|p|text.get(p[0].1..p[1].0).is_some_and(|v|v.chars().all(char::is_whitespace)));
 // Separated verbal particles can surround an actual object. This is a
 // discontinuous lexical candidate, not an invented contiguous source span.
 if !contiguous&&kind!="v"{return Ok(None);}if kind=="v"&&members[0].2["id"].as_u64()!=Some(root){return Ok(None);}
 let mut surfaces=vec![];for (a,b,_) in &members{let Some(raw)=text.get(*a..*b)else{return Ok(None);};surfaces.push(raw.to_lowercase());}let mut forms=BTreeSet::from([surfaces.join(" ")]);
 if let Some(space)=&model.semantic{if let Some(i)=members.iter().position(|m|m.2["id"].as_u64()==Some(root)){for lemma in space.lemmas(&surfaces[i]).into_iter(){let mut words=surfaces.clone();words[i]=lemma;forms.insert(words.join(" "));}}}
 let mut senses=BTreeMap::new();for form in &forms{cancelled(c)?;for row in bank.concepts_with_mode(&model.language,form,kind,true,c)?{let key=json!([row["englishSourceSynset"],row["sourceLemma"],row["unmappedOriginalForeignSense"]]).to_string();senses.entry(key).or_insert(row);}}
 Ok(Some(json!({"exactOriginalContiguousSourceSpan":if contiguous{json!([first as u64+offset,last as u64+offset])}else{Value::Null},"exactOriginalContiguousSourceText":if contiguous{text.get(first..last)}else{None},"originalPhraseComponents":members.iter().map(|(_,_,n)|json!({"originalSpan":span(n,offset),"originalSurface":n["surface"],"sourceDependencyRole":n["relation"],"actualSourceTokenId":n["id"]})).collect::<Vec<_>>(),"candidateWholePhraseLemmas":forms,"originalWholePhraseLexicalConceptAlternatives":senses.into_values().collect::<Vec<_>>(),"actualSourceSenseInventoryComplete":bank.complete(&forms,kind),"discontinuousParticleCandidate":!contiguous,"wholePhraseMeaningNotReducedToHead":true,"sourceEntityIdentityEstablished":false,"semanticSenseSelected":false})))
}
fn node_projection(model:&StructureModel,node:&Value,graph:&Value,text:&str,offset:u64,bank:&mut Lexicon,c:&AtomicBool)->Result<Value>{
 let a=node["byteSpan"][0].as_u64().ok_or("E_SCOPE: conceptual source start")?as usize;let b=node["byteSpan"][1].as_u64().ok_or("E_SCOPE: conceptual source end")?as usize;let surface=text.get(a..b).ok_or("E_SCOPE: conceptual source span")?;let pos=node["partOfSpeech"].as_str().unwrap_or("");let mut lemmas=BTreeSet::from([surface.to_lowercase()]);if let Some(space)=&model.semantic{lemmas.extend(space.lemmas(surface));}
 let mut candidates=BTreeMap::<String,Value>::new();if let Some(pos)=part(pos){for lemma in &lemmas{cancelled(c)?;for row in bank.concepts(&model.language,lemma,pos,c)?{let key=json!([row["englishSourceSynset"],row["sourceLemma"],row["unmappedOriginalForeignSense"]]).to_string();candidates.entry(key).or_insert(row);}}}
 // Distributional representations are source-language local. Only the
 // original interlingual concept identity can link different languages.
 let phrase=phrase_projection(model,node,graph,text,offset,bank,c)?;let local=model.semantic.as_ref().and_then(|s|s.representation(surface)).map(|v|hash(&v.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>()));let id=node["id"].as_u64().unwrap_or(0);let related=graph["tokens"].as_array().into_iter().flatten().filter(|n|n["head"].as_u64()==Some(id)||node["head"]==n["id"]).filter_map(|n|Some(json!({"originalSpan":span(n,offset)?,"sourceRole":n["relation"],"sourcePartOfSpeech":n["partOfSpeech"]}))).collect::<Vec<_>>();
 Ok(json!({"originalSourceSpan":span(node,offset),"originalSurface":surface,"predictedPartOfSpeech":pos,"predictedMorphology":node["tag"],"candidateSourceLemmas":lemmas,"actualOriginalWholePhraseHypothesis":phrase,"originalLexicalConceptAlternatives":candidates.into_values().collect::<Vec<_>>(),"actualSourceSenseInventoryComplete":part(pos).is_some_and(|p|bank.complete(&lemmas,p)),"localDistributionalRepresentationDigest":local,"sourceRoleContext":related,"conceptSelected":false,"meaningEstablished":false}))
}
fn project_with(model:&StructureModel,graph:&Value,text:&str,offset:u64,bank:&mut Lexicon,c:&AtomicBool)->Result<Value>{let nodes=graph["tokens"].as_array().ok_or("E_SCOPE: conceptual original token graph")?;let mut roles=vec![];for frame in graph["frames"].as_array().into_iter().flatten(){cancelled(c)?;let Some(root)=frame["head"].as_u64()else{continue;};let Some(predicate)=nodes.iter().find(|n|n["id"].as_u64()==Some(root))else{continue;};let pred=node_projection(model,predicate,graph,text,offset,bank,c)?;let mut arguments=vec![];for arg in frame["arguments"].as_array().into_iter().flatten(){let Some(h)=arg["head"].as_u64()else{continue;};let Some(n)=nodes.iter().find(|n|n["id"].as_u64()==Some(h))else{continue;};let mut row=node_projection(model,n,graph,text,offset,bank,c)?;row["predictedDependencyRole"]=arg["relation"].clone();arguments.push(row);}roles.push(json!({"predicate":pred,"predictedParentRelation":frame["parentRelation"],"directiveMorphology":frame["directiveMorphology"],"questionPunctuation":frame["questionPunctuation"],"argumentRoles":arguments,"semanticRoleMappingQualified":false}));}
 let factorized=role_domains::project(&roles);let mut scope=structural_scope(model,graph,text,offset)?;scope_meaning::enrich(model,graph,text,offset,&mut scope,bank,c)?;
 Ok(json!({"schema":"asterion.control.source-conceptual-role-hypotheses/1","sourceStructureRevision":model.revision,"sourceLanguage":model.language,"originalGraphDigest":hash(&serde_json::to_vec(graph).map_err(|e|e.to_string())?),"sourceRoleFrames":roles,"actualFactorizedSourceConceptRoles":factorized,"actualDeferredLexicalDomains":bank.deferred,"sourceLexicalInventoryCompleteForAdmittedDomains":bank.deferred.is_empty(),"originalStructuralScopeGraph":scope,"lexicalLookupsPerformed":bank.queries,"wholePhraseLexicalLookupsPerformed":bank.phrase_queries,"conceptualMappingAcrossLanguagesRequiresSameOriginalIli":true,"predictedRolesRemainHypotheses":true,"meaningEstablished":false,"externalEffectsAuthorized":false}))}
/// Shared-bank projection for alternative structures of the same original
/// utterance. Do not fetch a dictionary for every graph or infer equivalence
/// from cross-language distributional vectors.
pub fn alternatives(model:&StructureModel,graphs:&[&Value],text:&str,offset:u64,memory:u64,c:&AtomicBool)->Result<Vec<Value>>{let mut bank=Lexicon::new(&model.language,memory);let mut out=vec![];let mut extent=0u64;for graph in graphs{cancelled(c)?;let v=project_with(model,graph,text,offset,&mut bank,c)?;let n=(serde_json::to_vec(&v).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4);if extent.saturating_add(n)>memory/2{out.push(json!({"sourceRoleFrames":[],"actualConceptualProjectionDeferredByMemory":true,"originalGraphDigest":hash(&serde_json::to_vec(graph).map_err(|e|e.to_string())?),"meaningEstablished":false}));continue;}extent+=n;out.push(v);}Ok(out)}
