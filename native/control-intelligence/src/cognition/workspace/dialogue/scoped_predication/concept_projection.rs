//! Renewable, original-source concept proof for whole predication operands.
//! No isolated lexical similarity or nearest embedding is a role entailment.
//! Every source morphology/sense alternative remains represented, with a
//! separately qualified conditional reading when complete meaning is open.
use super::*;
use std::collections::VecDeque;

#[derive(Clone,Serialize,Deserialize)]
struct Lexeme{language:String,lemma:String,source_side:bool}
#[derive(Clone,Serialize,Deserialize)]
struct Parent{prior:Option<String>,relation:Option<String>,source_file_sha:Option<Value>}
#[derive(Clone,Serialize,Deserialize)]
struct Walk{source:String,frontier:VecDeque<String>,parents:BTreeMap<String,Parent>,targets:BTreeSet<String>}
#[derive(Clone,Serialize,Deserialize)]
pub(super) struct Projection{
 origin:Value,target:Value,lexemes:Vec<Lexeme>,at:usize,source_ids:BTreeSet<String>,target_ids:BTreeSet<String>,source_complete:bool,target_complete:bool,inventory:Vec<Value>,remaining_sources:VecDeque<String>,walk:Option<Walk>,paths:BTreeMap<String,Vec<Value>>,loaded:bool,work:u64,
}
pub(super) enum Progress{Pending,Absent,Proved(Value,bool)}
pub(super) struct Banks{memory:u64,lexical_each:u64,role_memory:u64,conditional_memo:BTreeMap<String,Value>,conditional_extent:u64,english:Option<control_language_structure::lexical_knowledge::Bank>,foreign:Option<control_language_structure::interlingual_bank::Bank>}
impl Banks{
 pub(super) fn new(memory:u64)->Self{Self{memory,lexical_each:memory/2,role_memory:memory/4,conditional_memo:BTreeMap::new(),conditional_extent:0,english:None,foreign:None}}
 fn english(&mut self)->Result<&mut control_language_structure::lexical_knowledge::Bank,String>{let m=self.lexical_each;if m<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Err(format!("E_RESOURCE: source concept ancestry needs {} bytes",control_language_structure::lexical_knowledge::minimum_verification_memory()?.saturating_mul(2)));}Ok(self.english.get_or_insert_with(||control_language_structure::lexical_knowledge::Bank::new(m)))}
 fn foreign(&mut self)->Result<&mut control_language_structure::interlingual_bank::Bank,String>{let m=self.lexical_each;if m/2<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Err(format!("E_RESOURCE: multilingual concept ancestry needs {} bytes",control_language_structure::lexical_knowledge::minimum_verification_memory()?.saturating_mul(4)));}Ok(self.foreign.get_or_insert_with(||control_language_structure::interlingual_bank::Bank::new(m)))}
}
// A lexical tree node may be compared across source languages only if
// every original morphology alternative proves one identical complete
// lexical concept. Verbal nodes additionally requalify their independently
// observed core-role orientation. A synonym string and distributional
// proximity never suffice to transport a nested proposition.
fn tree_inventory(banks:&mut Banks,identity:&Value,part:&str,c:&AtomicBool)->Result<Option<(String,Vec<Value>,BTreeSet<String>)>,String>{
 let Some(language)=identity["language"].as_str()else{return Ok(None);};let Some(forms)=identity["alternatives"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};
 let category=match part{"NOUN"=>"n","VERB"=>"v","ADJ"=>"a","ADV"=>"r",_=>return Ok(None)};let mut common=None::<String>;let mut receipts=vec![];let mut role_common=None::<BTreeSet<String>>;
 for form in forms{let Some(lemma)=form.as_str()else{return Ok(None);};let (ids,source_rows,proof)=if language=="en"{
  let original=banks.english()?.original_candidates(lemma,category,c)?;let ids=original.keys().cloned().collect::<BTreeSet<_>>();(ids,vec![],json!({"actualOriginalSenseInventory":original}))
 }else if matches!(language,"fr"|"de"|"ja"){
  let inventory=banks.foreign()?.source_lemma_evidence(language,lemma,Some(part),c)?;if inventory["originalUnmappedSourceSenseRows"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}
  let rows=banks.foreign()?.english_senses(language,lemma,Some(part),c)?;let ids=rows.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();let mapped=inventory["mappedOriginalSourceSenseRows"].as_array().into_iter().flatten().flat_map(|r|r["englishSourceSynsets"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();if ids!=mapped{return Ok(None);}let proof=json!({"actualOriginalCompleteForeignInventory":inventory,"actualOriginalMappedConcepts":rows});(ids,rows,proof)
 }else{return Ok(None);};
 let Some(concept)=ids.first().filter(|_|ids.len()==1)else{return Ok(None);};if common.as_ref().is_some_and(|prior|prior!=concept){return Ok(None);}common=Some(concept.clone());
 let mut anchors=BTreeSet::new();if part=="VERB"{let memory=banks.memory;anchors=role_anchors(language,lemma,&source_rows,&ids,banks.english()?,memory,c)?;if anchors.is_empty(){return Ok(None);}role_common=Some(match role_common.take(){Some(old)=>old.intersection(&anchors).cloned().collect(),None=>anchors.clone()});}
 receipts.push(json!({"actualOriginalLanguage":language,"actualOriginalLemma":lemma,"actualOriginalPartOfSpeech":part,"actualOriginalCompleteSingleConcept":concept,"actualOriginalLexicalInventory":proof,"actualIndependentlyQualifiedSourceCoreRoleMembers":anchors}));
 }
 Ok(common.map(|concept|(concept,receipts,role_common.unwrap_or_default())))
}
impl Banks{
 pub(super) fn exact_tree_lexical(&mut self,source:&Value,query:&Value,part:&str,c:&AtomicBool)->Result<Option<Value>,String>{
  if source==query{return Ok(Some(json!({"actualExactOriginalLexicalIdentity":source})));}
  if part=="PROPN"&&source["alternatives"]==query["alternatives"]&&source["alternatives"].as_array().is_some_and(|v|v.len()==1){return Ok(Some(json!({"actualExactSourceScopedProperNameSpelling":source["alternatives"],"actualNameNotUniversalWorldIdentity":true})));}
  let Some((a,ap,ar))=tree_inventory(self,source,part,c)?else{return Ok(None);};let Some((b,bp,br))=tree_inventory(self,query,part,c)?else{return Ok(None);};if a!=b{return Ok(None);}let common=ar.intersection(&br).cloned().collect::<BTreeSet<_>>();if part=="VERB"&&common.is_empty(){return Ok(None);}
  Ok(Some(json!({"actualExactCommonOriginalLexicalConcept":a,"actualOriginalSourceLexicalWitnesses":ap,"actualOriginalQueryLexicalWitnesses":bp,"actualSharedIndependentCoreRoleOrientation":common,"actualAllOriginalSourceAndQuerySensesPreserved":true,"actualNoUniversalTranslationAsserted":true})))
 }
}
impl Banks{
 // A source sense intersection is an explicitly conditional interpretation,
 // not an equivalence or permission to replace a retained fact. Reacquire
 // both original lexical inventories instead of trusting stored candidate IDs.
 fn original_lexeme_senses(&mut self,language:&str,lemma:&str,part:&str,c:&AtomicBool)->Result<(BTreeSet<String>,Value),String>{
  if language=="en"{let category=match part{"VERB"=>"v","NOUN"=>"n",_=>return Ok((BTreeSet::new(),Value::Null))};let original=self.english()?.original_candidates(lemma,category,c)?;return Ok((original.keys().cloned().collect(),json!({"actualOriginalSenseInventory":original})));}
  if !matches!(language,"fr"|"de"|"ja"){return Ok((BTreeSet::new(),Value::Null));}
  let original=self.foreign()?.source_lemma_evidence(language,lemma,Some(part),c)?;let rows=self.foreign()?.english_senses(language,lemma,Some(part),c)?;
  let ids=rows.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect();Ok((ids,json!({"actualOriginalSourceLemmaInventory":original,"actualMappedOriginalSenseWitnesses":rows})))
 }
 pub(super) fn conditional_nominal_identity(&mut self,source:&Value,requested:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
  if source["language"]==requested["language"]{return Ok(None);}
  let mut inventories=vec![];let mut sides=vec![];
  for head in [source,requested]{let Some(language)=head["language"].as_str()else{return Ok(None);};let Some(forms)=head["alternatives"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};let mut all=BTreeSet::new();for form in forms{let Some(lemma)=form.as_str()else{return Ok(None);};let(ids,proof)=self.original_lexeme_senses(language,lemma,"NOUN",c)?;all.extend(ids);inventories.push(json!({"actualOriginalLanguage":language,"actualOriginalLemma":lemma,"actualOriginalLexicalEvidence":proof}));}sides.push(all);}
  let common=sides[0].intersection(&sides[1]).cloned().collect::<BTreeSet<_>>();if common.is_empty(){return Ok(None);}
  Ok(Some(json!({"actualConditionalOriginalSharedNounConcepts":common,"actualOriginalNominalSenseInventories":inventories,"actualSourceAndRequestedDescription": [source,requested],"actualContextMeaningAlternativesRemain":true,"actualNoReferentIdentityEstablished":true})))
 }
 pub(super) fn conditional_predicate_identity(&mut self,source:&Value,requested:&Value,source_roles:&[Value],requested_roles:&[Value],c:&AtomicBool)->Result<Option<Value>,String>{
  let(Some(sl),Some(tl),Some(slemma),Some(tlemma))=(source["language"].as_str(),requested["language"].as_str(),source["lemma"].as_str(),requested["lemma"].as_str())else{return Ok(None);};
  let (language,foreign,english,fr,er)=if sl=="en"{(tl,tlemma,slemma,requested_roles,source_roles)}else if tl=="en"{(sl,slemma,tlemma,source_roles,requested_roles)}else{return Ok(None);};
  let inventory=|rows:&[Value]|rows.iter().map(|r|match r["role"].as_str()?{"subject"=>Some("nsubj".to_owned()),"object"=>Some("obj".to_owned()),"indirect-object"=>Some("iobj".to_owned()),_=>None}).collect::<Option<Vec<_>>>();
  let (Some(a),Some(b))=(inventory(fr),inventory(er))else{return Ok(None);};if a.len()!=b.len()||a.is_empty(){return Ok(None);}let cache_key=json!([language,foreign,english,a,b]).to_string();if let Some(row)=self.conditional_memo.get(&cache_key){return Ok(Some(row.clone()));}
  let (foreign_ids,foreign_proof)=self.original_lexeme_senses(language,foreign,"VERB",c)?;let(english_ids,english_proof)=self.original_lexeme_senses("en",english,"VERB",c)?;
  let common=foreign_ids.intersection(&english_ids).cloned().collect::<BTreeSet<_>>();if common.is_empty(){return Ok(None);}
  // The lexical source currently has independent intransitive and
  // transitive frames. Unavailable frame evidence remains open rather
  // than allowing a structurally unsupported proposition to become true.
  let mut frames=vec![];for concept in common{if let Some(frame)=self.english()?.original_verb_role_witness(english,&concept,b.len(),c)?{frames.push(json!({"actualOriginalSharedConcept":concept,"actualOriginalEnglishFrameWitness":frame}));}}if frames.is_empty(){return Ok(None);}
  self.english.take();self.foreign.take();let role_grant=self.memory.saturating_sub(self.conditional_extent)/2;let Some(role_proof)=control_language_structure::parallel_argument_runtime::source_disjoint_role_proposals(language,foreign,english,&a,&b,role_grant,c)?else{return Ok(None);};
  let programs=role_proof["actualCompetingRolePrograms"].as_array().ok_or("E_INTEGRITY: source-disjoint role proposals")?;let mut same=vec![];
  for program in programs{let agrees=program["actualMappedRoleInventory"].as_array().is_some_and(|rows|rows.iter().all(|r|r["sourceRole"]==r["targetRole"]));if agrees&&program["actualDistinctOriginalDocuments"].as_u64().unwrap_or(0)>1&&program["actualDistinctOtherPredicatePairs"].as_u64().unwrap_or(0)>1{same.push(program);}else if !agrees{return Ok(None);}}
  if same.is_empty(){return Ok(None);}
  let proof=json!({"actualConditionalOriginalPredicateRoleTransfer":true,"actualOriginalForeignPredicateInventory":foreign_proof,"actualOriginalEnglishPredicateInventory":english_proof,"actualSharedOriginalSenseAndFrameAlternatives":frames,"actualSourceDisjointStructuralAnalogy":role_proof,"actualContextMeaningAlternativesRemain":true,"actualCurrentPredicateAndRoleIdentityNotEstablished":true});let extent=(serde_json::to_vec(&proof).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8).saturating_add(cache_key.len()as u64+256);let next=self.conditional_extent.saturating_add(extent);let remaining_each=self.memory.saturating_sub(next)/2;if next<=self.role_memory/4&&remaining_each/2>=control_language_structure::lexical_knowledge::minimum_verification_memory()?{self.conditional_extent=next;self.lexical_each=remaining_each;self.conditional_memo.insert(cache_key,proof.clone());}Ok(Some(proof))
 }
}

fn lexemes(head:&Value,source_side:bool)->Option<Vec<Lexeme>>{let language=head["language"].as_str()?;if !matches!(language,"en"|"fr"|"de"|"ja"){return None;}let values=head["alternatives"].as_array()?;if values.is_empty(){return None;}values.iter().map(|v|Some(Lexeme{language:language.into(),lemma:v.as_str()?.into(),source_side})).collect()}
/// Composition supplies the monotonicity proof. Only native explicit
/// existential noun operands (or typed existential question variable)
/// may change category. Neither a definite referring description nor
/// an unidentified quantifier may inherit a class relation by spelling.
pub(super) fn start(narrow:&Value,broad:&Value)->Option<Projection>{
 if narrow["mode"]!="existential-description"||!matches!(broad["mode"].as_str(),Some("existential-description"|"query-variable"))||narrow["actualNominalHeadPartOfSpeech"]!="NOUN"||broad["actualNominalHeadPartOfSpeech"]!="NOUN"||nonempty(&narrow["constraints"])||nonempty(&broad["constraints"])||narrow["head"]==broad["head"]{return None;}
 let mut lexical=lexemes(&narrow["head"],true)?;lexical.extend(lexemes(&broad["head"],false)?);
 Some(Projection{origin:narrow["head"].clone(),target:broad["head"].clone(),lexemes:lexical,at:0,source_ids:BTreeSet::new(),target_ids:BTreeSet::new(),source_complete:true,target_complete:true,inventory:vec![],remaining_sources:VecDeque::new(),walk:None,paths:BTreeMap::new(),loaded:false,work:0})
}
fn lexical_inventory(bank:&mut Banks,l:&Lexeme,c:&AtomicBool)->Result<(BTreeSet<String>,bool,Value),String>{
 if l.language=="en"{
  let original=bank.english()?.original_candidates(&l.lemma,"n",c)?;let ids=original.keys().cloned().collect::<BTreeSet<_>>();
  let complete=!ids.is_empty();
  return Ok((ids.clone(),complete,json!({"actualOriginalLanguage":l.language,"actualOriginalLemma":l.lemma,"actualOriginalNounSenseOrdinals":original,"actualOriginalSenseIds":ids,"actualCompleteOriginalNounInventory":complete})));
 }
 let inventory=bank.foreign()?.source_lemma_evidence(&l.language,&l.lemma,Some("NOUN"),c)?;
 let rows=bank.foreign()?.english_senses(&l.language,&l.lemma,Some("NOUN"),c)?;
 let ids=rows.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let mapped=inventory["mappedOriginalSourceSenseRows"].as_array().into_iter().flatten().flat_map(|r|r["englishSourceSynsets"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();
 let complete=!ids.is_empty()&&ids==mapped&&inventory["originalUnmappedSourceSenseRows"].as_array().is_some_and(|v|v.is_empty());
 Ok((ids.clone(),complete,json!({"actualOriginalLanguage":l.language,"actualOriginalLemma":l.lemma,"actualOriginalSourceLemmaInventory":inventory,"actualMappedOriginalNounWitnesses":rows,"actualOriginalSenseIds":ids,"actualCompleteOriginalNounInventory":complete})))
}
fn path(w:&Walk,target:&str)->Result<Value,String>{let mut current=target.to_owned();let mut nodes=vec![current.clone()];let mut edges=vec![];while let Some(prior)=w.parents.get(&current){let Some(parent)=prior.prior.as_ref()else{break;};edges.push(json!({"from":parent,"to":current,"actualOriginalRelation":prior.relation,"actualOriginalSourceSynsetFileSha256":prior.source_file_sha}));current=parent.clone();nodes.push(current.clone());}
 if current!=w.source{return Err("E_INTEGRITY: original concept ancestry predecessor".into());}nodes.reverse();edges.reverse();Ok(json!({"sourceSense":w.source,"targetSense":target,"actualExactNativeOriginalConceptPath":nodes,"actualOriginalTaxonomyEdges":edges}))}
impl Projection{
 pub(super) fn step(&mut self,banks:&mut Banks,c:&AtomicBool)->Result<Progress,String>{
  if c.load(Ordering::Acquire){return Ok(Progress::Pending);}
  if self.at<self.lexemes.len(){let l=&self.lexemes[self.at];let (ids,complete,receipt)=lexical_inventory(banks,l,c)?;
   if l.source_side{self.source_complete&=complete;self.source_ids.extend(ids);}else{self.target_complete&=complete;self.target_ids.extend(ids);}
   self.inventory.push(receipt);self.at+=1;self.work=self.work.saturating_add(1);return Ok(Progress::Pending);
  }
  if !self.loaded{if self.source_ids.is_empty()||self.target_ids.is_empty(){return Ok(Progress::Absent);}self.remaining_sources=self.source_ids.iter().cloned().collect();self.loaded=true;}
  if let Some(walk)=self.walk.as_mut(){
   if let Some(node)=walk.frontier.front().cloned(){
    // Source read before changing the continuation so a resource stall
    // resumes at this exact original synset, not at the beginning.
    let original=banks.english()?.original_concept(&node,c)?.ok_or("E_INTEGRITY: original concept path source absent")?;
    let synset=&original["originalSynset"];if synset["partOfSpeech"]!="n"{return Err("E_INTEGRITY: non-noun in original noun ancestry".into());}
    walk.frontier.pop_front();if self.target_ids.contains(&node){walk.targets.insert(node.clone());}
    if walk.targets==self.target_ids{walk.frontier.clear();self.work=self.work.saturating_add(1);return Ok(Progress::Pending);}
    for relation in ["hypernym","instance_hypernym"]{for next in synset[relation].as_array().into_iter().flatten().filter_map(Value::as_str){
      if !walk.parents.contains_key(next){walk.parents.insert(next.into(),Parent{prior:Some(node.clone()),relation:Some(relation.into()),source_file_sha:Some(original["originalSynsetFileSha256"].clone())});walk.frontier.push_back(next.into());}
    }}
    self.work=self.work.saturating_add(1);return Ok(Progress::Pending);
   }
   let walk=self.walk.take().unwrap();let receipts=walk.targets.iter().map(|target|path(&walk,target)).collect::<Result<Vec<_>,_>>()?;
   self.paths.insert(walk.source,receipts);return Ok(Progress::Pending);
  }
  if let Some(source)=self.remaining_sources.pop_front(){let mut frontier=VecDeque::new();frontier.push_back(source.clone());self.walk=Some(Walk{source:source.clone(),frontier,parents:BTreeMap::from([(source,Parent{prior:None,relation:None,source_file_sha:None})]),targets:BTreeSet::new()});return Ok(Progress::Pending);}
  let mut common:Option<BTreeSet<String>>=None;let mut any=false;
  for paths in self.paths.values(){let ids=paths.iter().filter_map(|r|r["targetSense"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();any|=!ids.is_empty();common=Some(match common.take(){Some(old)=>old.intersection(&ids).cloned().collect(),None=>ids});}
  if !any{return Ok(Progress::Absent);}let common=common.unwrap_or_default();let strict=self.source_complete&&self.target_complete&&common==self.target_ids;
  let receipt=json!({"actualNarrowerSourceConcept":self.origin,"actualBroaderRequestedConcept":self.target,"actualOriginalSenseInventories":self.inventory,"actualAllOriginalSourceSenseIds":self.source_ids,"actualAllOriginalTargetSenseIds":self.target_ids,"actualSourceInventoryComplete":self.source_complete,"actualTargetInventoryComplete":self.target_complete,"actualOriginalConceptAncestryPathsBySourceSense":self.paths,"actualCommonTargetSenseIds":common,"actualAllOriginalSourceAndTargetReadingsEntail":strict,"actualCompleteRequiredTargetAncestrySearch":true,"actualOriginalSourceNodesRead":self.work,"actualClassInclusionNotIndividualIdentity":true,"actualContextMeaningAlternativesRemain":!strict,"worldFactsAsserted":false});
  Ok(Progress::Proved(receipt,!strict))
 }
}
