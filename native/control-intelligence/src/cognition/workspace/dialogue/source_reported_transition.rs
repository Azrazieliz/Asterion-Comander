//! Read a source-attributed directed endpoint when a later ordinary definite
//! property query refers to its exact original role. A reported transition
//! is not a physical action or proof of the present world state. The same
//! query works on different original role identities and endpoint values.
use super::*;
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn token(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn span(n:&Value)->Option<(usize,usize)>{Some((n["byteSpan"][0].as_u64()?as usize,n["byteSpan"][1].as_u64()?as usize))}
fn case_term(role:&str)->Option<(String,String)>{
 let (kind,raw)=role.split_once(':')?;if !matches!(kind,"temporal"|"location"|"oblique"){return None;}let terms:Value=serde_json::from_str(raw).ok()?;let [term]=terms.as_array()?.as_slice()else{return None;};let [value]=term["alternatives"].as_array()?.as_slice()else{return None;};Some((term["language"].as_str()?.to_owned(),value.as_str()?.to_owned()))
}
/// The directional semantic operator is shared across languages. English's
/// independently represented canonical case roles supply the endpoint
/// relation. Other languages may acquire corresponding markers from the
/// actual same-predicate bilingual original participant occurrences rather
/// than from language-specific synonyms or a compulsory dictionary table.
fn endpoint_roles(roles:&[Value],predicate:&Value,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Option<(usize,usize,Value)>,String>{
 let terms=roles.iter().enumerate().filter_map(|(i,r)|Some((i,case_term(r["role"].as_str()?)?))).collect::<Vec<_>>();
 if terms.len()<2{return Ok(None);}
 let language=predicate["language"].as_str().unwrap_or("");
 if language=="en"{
  let from=terms.iter().filter(|(_,r)|r.0=="en"&&r.1=="from").collect::<Vec<_>>();let to=terms.iter().filter(|(_,r)|r.0=="en"&&r.1=="to").collect::<Vec<_>>();
  if let ([a],[b])=(from.as_slice(),to.as_slice()){return Ok(Some((a.0,b.0,json!({"actualOriginalCanonicalDirectionalCaseRoles":[&a.1,&b.1]}))));}return Ok(None);
 }
 if !matches!(language,"fr"|"de"|"ja"){return Ok(None);}let Some(lemma)=predicate["lemma"].as_str()else{return Ok(None);};
 let mut dictionary=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let senses=match dictionary.english_senses(language,lemma,Some("VERB"),c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let mut english_members=BTreeSet::new();for row in senses{if !predicate["originalConceptIds"].as_array().is_some_and(|ids|ids.contains(&row["englishSourceSynset"])){continue;}for m in row["englishOriginalConcept"]["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str){english_members.insert(m.to_lowercase().replace('_'," "));}}
 let mut support=BTreeMap::<(usize,usize),Vec<Value>>::new();let mut competing=BTreeSet::<String>::new();let mut retained=0u64;
 for member in english_members{
  if *work==0{return Ok(None);}*work-=1;if c.load(Ordering::Acquire){return Err("E_CANCELLED: native directional source role acquisition".into());}
  let evidence=match control_language_structure::parallel_argument_runtime::lookup(language,lemma,&member,memory/2){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
  let Some(evidence)=evidence else{continue};
  for event in evidence["actualSourceExamples"]["shownEvents"].as_array().into_iter().flatten(){
   if *work==0{return Ok(None);}*work-=1;if c.load(Ordering::Acquire){return Err("E_CANCELLED: native directional source role evidence".into());}
   let mut observed=BTreeMap::<usize,(&str,&Value)>::new();let mut ambiguous=false;
   for(i,(lang,marker))in &terms{if lang!=language{continue;}let role=format!("obl[{marker}]");let exact=event["roles"].as_array().into_iter().flatten().filter(|r|r["sourceRole"]==role&&(r["independentAnchor"].is_object()||r["independentIdentityWitness"].is_object())).collect::<Vec<_>>();
    if let [r]=exact.as_slice(){if let Some(target)=r["targetRole"].as_str(){observed.insert(*i,(target,r));}}else if exact.len()>1{ambiguous=true;}
   }
   if ambiguous||observed.len()<2{continue;}
   let from=observed.iter().filter(|(_,r)|r.0=="obl[from]").collect::<Vec<_>>();let to=observed.iter().filter(|(_,r)|r.0=="obl[to]").collect::<Vec<_>>();
   if let ([a],[b])=(from.as_slice(),to.as_slice()){
    let key=(*a.0,*b.0);let proof=json!({"actualOriginalForeignPredicate":lemma,"actualIndependentEnglishSourcePredicate":member,"actualOriginalBilingualSourceDocument":event["document"],"actualOriginalForeignTextSha256":event["sourceTextSha256"],"actualOriginalEnglishTextSha256":event["targetTextSha256"],"actualOriginalFromParticipant":a.1.1,"actualOriginalToParticipant":b.1.1,"actualSameEventDirectionalMappingNotUniversalCaseIdentity":true});
    let extent=super::super::super::json_wire_extent(&proof).saturating_mul(4);if retained.saturating_add(extent)>memory/4{return Ok(None);}retained+=extent;support.entry(key).or_default().push(proof);
   }else if observed.values().any(|r|matches!(r.0,"obl[from]"|"obl[to]")){competing.insert(json!(observed.iter().map(|(i,r)|json!([i,r.0])).collect::<Vec<_>>()).to_string());}
  }
 }
 if support.len()!=1||!competing.is_empty(){return Ok(None);}
 let((a,b),rows)=support.into_iter().next().unwrap();let documents=rows.iter().filter_map(|r|r["actualOriginalBilingualSourceDocument"].as_str()).collect::<BTreeSet<_>>();
 if documents.len()<2{return Ok(None);}
 Ok(Some((a,b,json!({"actualSourceLanguage":language,"actualIndependentlyObservedBilingualEndpointRoleEvidence":rows,"actualOriginalDocumentCount":documents.len(),"actualSamePredicateEvidenceNotUniversalRoleIdentity":true}))))
}
fn query_role(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,memory:u64,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(None)};let roots=nodes.iter().filter(|n|n["head"]==0&&pos(n)=="NOUN").collect::<Vec<_>>();let [root]=roots.as_slice()else{return Ok(None)};let Some(root_id)=id(root)else{return Ok(None)};
 let wh=nodes.iter().filter(|n|pos(n)=="PRON"&&rel(n)=="nsubj"&&n["head"]==root_id&&n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")||t.contains("PronType=Rel"))).collect::<Vec<_>>();let [wh]=wh.as_slice()else{return Ok(None)};
 let cop=nodes.iter().filter(|n|rel(n)=="cop"&&n["head"]==root_id&&pos(n)=="AUX").collect::<Vec<_>>();let [cop]=cop.as_slice()else{return Ok(None)};
 let det=nodes.iter().filter(|n|rel(n)=="det"&&n["head"]==root_id&&pos(n)=="DET").collect::<Vec<_>>();let [det]=det.as_slice()else{return Ok(None)};
 let article=token(det).to_lowercase();let definite=match model.language.as_str(){"en"=>article=="the","fr"=>matches!(article.as_str(),"le"|"la"|"les"|"l'"|"l’"),"de"=>matches!(article.as_str(),"der"|"die"|"das"|"den"|"dem"|"des"),_=>false};if !definite{return Ok(None)};
 // A property question about a definite source role, not an ordinary
 // indefinite definition or a hypothetical request. Inherited question
 // force from a verified parent clause is accepted by the common path.
 if !s.text.trim_end().ends_with(['?','？'])&&s.discourse["actualInheritedSourceInterrogativeForce"]["actualExactOriginalChildSha256"]!=asterion_store::persistence::hash(s.text.as_bytes()){return Ok(None);}
 let covered=BTreeSet::from([root_id,id(wh).unwrap_or_default(),id(cop).unwrap_or_default(),id(det).unwrap_or_default()]);
 let extended=nodes.iter().any(|n|!id(n).is_some_and(|i|covered.contains(&i))&&pos(n)!="PUNCT");
 let mut bounds=nodes.iter().filter_map(|n|span(n).map(|p|(p,token(n)))).collect::<Vec<_>>();bounds.sort_by_key(|r|r.0);let mut end=0;for((a,b),text)in bounds{if a<end||s.text.get(a..b)!=Some(text)||s.text.get(end..a).is_none_or(|v|!v.trim().is_empty()){return Ok(None);}end=b;}if s.text.get(end..).is_none_or(|v|!v.trim().is_empty()){return Ok(None);}
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original reported endpoint question".into());}let forms=super::super::source_lexical_forms::token_forms(model,root,memory)?;let mut alternatives=forms.keys().cloned().collect::<BTreeSet<_>>();alternatives.insert(token(root).to_lowercase());
 let mut nominal=Value::Null;
 if extended{
  // Resolve the *complete* nominal scope through the ordinary native
  // composition path. The original matrix question operator and copula
  // remain exact separately covered framing tokens.
  let framing=BTreeSet::from([id(wh).unwrap_or_default(),id(cop).unwrap_or_default()]);
  let mut projected=g.clone();let kept=nodes.iter().filter(|n|!id(n).is_some_and(|i|framing.contains(&i))).cloned().collect::<Vec<_>>();
  if kept.iter().any(|n|n["head"].as_u64().is_some_and(|i|framing.contains(&i))){return Ok(None);}
  projected["tokens"]=json!(kept);if let Some(row)=projected.as_object_mut(){row.remove("frames");}
  let pack=if model.language=="en"{None}else{control_language_structure::multilingual_pack::get(&model.language,grant["memoryBytes"].as_u64().unwrap_or(64<<20))?};
  let Some(role)=super::super::scoped_predication::contextual_fragment_operand(s,model,pack,&projected,0,grant,c)?else{return Ok(None);};
  if role["actualCompleteOriginalFragmentCoverage"]!=true||!role["actualOriginalFragmentOperand"].is_object(){return Ok(None);}nominal=role;
 }
 Ok(Some(json!({"actualRequestedTopicLexicalIdentity":{"language":model.language,"alternatives":alternatives},"actualRequestedCompleteTopicOperand":nominal["actualOriginalFragmentOperand"],"actualOriginalNominalTopicScope":nominal,"actualOriginalDefiniteTopicToken":root,"actualOriginalInterrogativeRole":wh,"actualOriginalCopularRelation":cop,"actualOriginalDefiniteDeterminer":det,"actualOriginalCoveredSourceGraph":g,"actualExactSourceQuestionSha256":asterion_store::persistence::hash(s.text.as_bytes())})))
}
/// A live owner report is re-read and attributed. Require the exact prior
/// proposition and two independently source-bound directed operands; never
/// assert that an action took place or that the reported destination is a
/// separately observed current external value.
/// Re-open the actual live attributed fact inventory. The same acquisition
/// is used for original delivery and terminal verification; no answer or
/// candidate-generated completion marker can stand in for the source.
fn collect_endpoint_candidates(s:&Interaction,query:&Value,grant:&Value,c:&AtomicBool)->Result<Option<(BTreeMap<String,Value>,Vec<Value>)>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let requested=&query["actualRequestedTopicLexicalIdentity"];let mut accepted=BTreeMap::<String,Value>::new();let mut competing=Vec::new();let mut used=0u64;let mut work=grant["work"].as_u64().unwrap_or(0);
 for fact in &s.knowledge.bases{if c.load(Ordering::Acquire){return Err("E_CANCELLED: current attributed endpoint retrieval".into());}if work==0{return Ok(None);}work-=1;
  if fact.atom.predicate!="source_scoped_predication"||fact.atom.negative||fact.epistemic.conditional()||!fact.valid.contains(s.time)||fact.sources.is_empty(){continue;}
  let Some(frame)=fact.atom.arguments.get(1)else{continue};let Some(original)=frame["actualOriginalSourceClauseDisplay"].as_str()else{continue};
  // A reported possible/conditional change must not become an ordinary
  // factual answer through the endpoint projection. Preserve these scopes
  // as competing source statements rather than independently assert them.
  let scoped=&frame["scope"];
  let ordinary=scoped["mandatoryEmbeddedClauseScopes"].as_array().is_some_and(Vec::is_empty)&&scoped["auxiliaryOperators"].as_array().is_some_and(Vec::is_empty)&&scoped["mandatorySourceModifiers"].as_array().is_some_and(Vec::is_empty)&&scoped["actualFiniteRootMood"].is_null();
  let Some(roles)=frame["roles"].as_array()else{continue;};let mut topic=Vec::new();for role in roles.iter().filter(|r|matches!(r["role"].as_str(),Some("object"|"subject"))){let operand=&role["operand"];
   if query["actualRequestedCompleteTopicOperand"].is_object(){
    if let Some(proof)=super::super::scoped_predication::retained_property_topic_operand(operand,&query["actualRequestedCompleteTopicOperand"],memory/8,&mut work,c)?{topic.push(json!({"actualOriginalTopicRole":role,"actualExactLexicalSourceRoleCorrespondence":proof}));}
   }else{
    if operand["head"].is_null()||!operand["constraints"].as_array().is_some_and(|v|v.iter().all(|d|d["relation"]=="det")){continue;}
    if let Some((proof,conditional))=super::super::scoped_predication::retained_topic_identity(&operand["head"],requested,memory/8,c)?{if !conditional{topic.push(json!({"actualOriginalTopicRole":role,"actualExactLexicalSourceRoleCorrespondence":proof}));}}
   }
  }if topic.len()!=1{continue;}
  let positives=s.knowledge.live_relation_beliefs(&fact.atom.predicate,fact.atom.arguments.len(),s.time).filter(|b|b.atom==fact.atom&&!b.epistemic.conditional()&&b.valid.contains(s.time)).collect::<Vec<_>>();
  if positives.is_empty()||s.knowledge.live_relation_beliefs(&fact.atom.predicate,fact.atom.arguments.len(),s.time).any(|b|b.atom==fact.atom.opposite()&&!b.epistemic.conditional()&&b.valid.contains(s.time)){continue;}
  let endpoints=endpoint_roles(roles,&fact.atom.arguments[0],memory/4,&mut work,c)?;
  let Some((a,b,directional))=endpoints else{let row=json!({"actualOtherOriginalSourceStatement":original,"sourceRoots":fact.sources,"actualOriginalTopicIdentity":topic,"actualOriginalScope":scoped});let charge=super::super::super::json_wire_extent(&row).saturating_mul(4);if used.saturating_add(charge)>memory/8{return Ok(None);}used+=charge;competing.push(row);continue;};
  let initial=&roles[a];let result=&roles[b];
  if !ordinary{let row=json!({"actualOtherOriginalSourceStatement":original,"sourceRoots":fact.sources,"actualOriginalTopicIdentity":topic,"actualOriginalScope":scoped,"actualEndpointScopeRequiresFurtherInterpretation":true});let charge=super::super::super::json_wire_extent(&row).saturating_mul(4);if used.saturating_add(charge)>memory/8{return Ok(None);}used+=charge;competing.push(row);continue;}
  let Some(endpoint)=result["operand"]["display"].as_str().filter(|v|!v.is_empty())else{continue;};
  if !original.contains(endpoint)||!initial["operand"]["display"].as_str().is_some_and(|v|!v.is_empty()&&original.contains(v)){continue;}
  let proof=json!({"actualOriginalLiveScopedFactId":fact.id,"actualOriginalAttributedAtom":fact.atom,"actualOriginalSourceRoots":fact.sources,"actualOriginalSourceStatement":original,"actualOriginalScope":scoped,"actualOriginalTopicRoleWitness":topic,"actualOriginalInitialEndpoint":initial,"actualOriginalResultEndpoint":result,"actualOriginalDirectionalRoleAcquisition":directional,"actualReportedEndpointValue":endpoint,"actualCurrentExternalStateIndependentlyObserved":false});
  let cost=super::super::super::json_wire_extent(&proof).saturating_mul(4);if used.saturating_add(cost)>memory/8{return Ok(None);}used+=cost;accepted.entry(endpoint.to_lowercase()).or_insert(proof);
 }
 Ok(Some((accepted,competing)))
}
fn endpoint_surface(language:&str,proof:&Value,competing:&[Value])->String{
 let endpoint=proof["actualReportedEndpointValue"].as_str().unwrap_or("");
 let original=proof["actualOriginalSourceStatement"].as_str().unwrap_or("");let mut text=match language{"fr"=>format!("Le point d’arrivée indiqué dans votre déclaration est {endpoint} : « {original} »"),"de"=>format!("Der in Ihrer ursprünglichen Aussage genannte Endpunkt ist {endpoint}: „{original}“"),_=>format!("You reported {endpoint} as the new endpoint: “{original}”")};
 if !competing.is_empty(){let intro=match language{"fr"=>"Autres déclarations pertinentes, dont je n’ai pas établi l’ordre de remplacement :","de"=>"Weitere relevante Aussagen, deren zeitliche Ersetzung noch nicht festgestellt ist:",_=>"Other relevant statements whose supersession order I have not established:"};text.push_str("\n");text.push_str(intro);for row in competing{if let Some(source)=row["actualOtherOriginalSourceStatement"].as_str(){text.push_str("\n• ");text.push_str(source);}}}
 text
}
pub(super) fn begin(s:&mut Interaction,model:&control_language_structure::StructureModel,g:&Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(query)=query_role(s,model,g,memory/4,grant,c)?else{return Ok(false);};
 let Some((accepted,competing))=collect_endpoint_candidates(s,&query,grant,c)?else{return Ok(false);};
 // Distinct live reported endpoints are genuine competing source readings.
 // Do not infer the latest value by fact array order or manufacture a
 // state supersession absent from the source record.
 if accepted.len()!=1{return Ok(false);}let proof=accepted.into_values().next().unwrap();let text=endpoint_surface(&model.language,&proof,&competing);
 s.meaning=json!({"act":"source-proposition-discourse-query","actualOriginalContextOperation":"reported-directed-endpoint","actualOriginalQueryRole":query,"actualOriginalEndpointSourceScope":proof["actualOriginalSourceRoots"],"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-proposition-discourse-query","actualOriginalQuestionSource":s.source,"actualAttributedReportedEndpoint":proof,"actualCompetingRelatedSourceStatements":competing,"actualExternalWorldValueIndependentlyEstablished":false,"actualReportedTransitionNotGeneralPropertyIdentity":true,"currentFactualContextUnmodified":true,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false});if !s.answers["actualCompetingRelatedSourceStatements"].as_array().is_some_and(Vec::is_empty){s.answers["objectiveComplete"]=json!(false);}s.responses.push(json!({"text":text,"basis":"exact-original-directed-source-role-retrieval"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;Ok(true)
}

/// Re-evaluate the exact native grammatical request, the attributed role
/// identity and the complete current live source inventory. A current
/// source-bound answer can fulfill its original read without asserting
/// external world truth or authorizing a correction to Knowledge.
pub(super) fn validated_endpoint(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if s.meaning["act"]!="source-proposition-discourse-query"||s.meaning["actualOriginalContextOperation"]!="reported-directed-endpoint"||s.answers["externalEffectsAuthorized"]!=false{return Ok(None);}
 let previous=&s.meaning["actualOriginalQueryRole"];let Some(language)=previous["actualRequestedTopicLexicalIdentity"]["language"].as_str()else{return Ok(None);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let model=if language=="en"{control_language_structure::embedded::model(memory)?}else{let Some(pack)=control_language_structure::multilingual_pack::get(language,memory)?else{return Ok(None);}; &pack.model};
 let Some(query)=query_role(s,model,&previous["actualOriginalCoveredSourceGraph"],memory/4,grant,c)?else{return Ok(None);};if query!=*previous{return Ok(None);}
 let Some((accepted,competing))=collect_endpoint_candidates(s,&query,grant,c)?else{return Ok(None);};
 if accepted.len()!=1{return Ok(None);}let proof=accepted.into_values().next().unwrap();
 if s.answers["actualAttributedReportedEndpoint"]!=proof||s.answers["actualCompetingRelatedSourceStatements"]!=json!(competing){return Ok(None);}
 let text=endpoint_surface(language,&proof,&competing);
 if !s.responses.iter().any(|r|r["text"]==text&&r["basis"]=="exact-original-directed-source-role-retrieval"){return Ok(None);}
 Ok(Some(json!({"schema":"asterion.control.validated-native-attributed-endpoint/1","actualOriginalSource":s.source,"actualOriginalSourceTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalSourceOffset":s.source_text_origin_offset,"actualKnowledgeRevision":s.knowledge.revision,"actualOriginalQueryRole":query,"actualCurrentAttributedEndpointProof":proof,"actualCurrentCompetingSourceStatements":competing,"actualCompleteOriginalAttributedEndpointRequest":competing.is_empty(),"actualExactDeliveryText":text,"actualExactDeliverySha256":asterion_store::persistence::hash(text.as_bytes()),"actualLiveSourceInventoryReplayed":true,"actualOriginalLexicalAndDirectionalRoleReplayed":true,"actualExternalWorldValueIndependentlyEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false})))
}
