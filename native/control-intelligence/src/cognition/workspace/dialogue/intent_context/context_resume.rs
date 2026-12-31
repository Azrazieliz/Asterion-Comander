//! Shared long-context continuation: an acquired source utterance chooses a
//! discourse operation over a live retained issue, then resumes the original
//! native query/goal/branch rather than treating the follow-up as a new task.
//! Selection, factual evidence, provisional assumptions and action authority
//! remain separate. Lexical affinity is proposal evidence, not identity.
use super::*;
#[path="context_resume/operation_acquisition.rs"] mod operation_acquisition;
#[path="context_resume/assessment_compare.rs"] mod assessment_compare;
pub(super) fn contextual_operation_observation(s:&Interaction)->Result<Value,String>{operation_acquisition::observe(s)}
const PENDING:&str="pendingSharedContextContinuation";
const RESUME_SCHEMA:&str="asterion.control.source-context-continuation/1";
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn word(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn children(nodes:&[Value],root:u64)->impl Iterator<Item=&Value>{nodes.iter().filter(move|n|n["head"].as_u64()==Some(root))}
fn subtree(nodes:&[Value],root:u64)->BTreeSet<u64>{let mut ids=BTreeSet::new();let mut agenda=vec![root];while let Some(i)=agenda.pop(){if ids.insert(i){agenda.extend(children(nodes,i).filter_map(id));}}ids}
fn span(nodes:&[Value],ids:&BTreeSet<u64>,text:&str)->Option<(usize,usize)>{
 let mut spans=nodes.iter().filter(|n|id(n).is_some_and(|i|ids.contains(&i))).map(|n|Some((n["byteSpan"][0].as_u64()?as usize,n["byteSpan"][1].as_u64()?as usize))).collect::<Option<Vec<_>>>()?;spans.sort();if spans.windows(2).any(|p|text.get(p[0].1..p[1].0).is_none_or(|v|!v.chars().all(char::is_whitespace))){return None;}let a=spans.first()?.0;let b=spans.last()?.1;text.get(a..b)?;Some((a,b))
}
const OPS:[(&str,&[&str]);13]=[("explain",&["explain","clarify","justify","reason","explanation"]),("reconsider",&["reconsider","reassess","review","revisit","reevaluate","evaluate","update","check"]),("continue",&["continue","resume","proceed","advance","progress","remaining","remain"]),("compare",&["compare","contrast","difference","different","similarity"]),("suspend-intent",&["pause","suspend","postpone","defer","stop"]),("cancel-intent",&["cancel","abandon","withdraw","terminate","stop"]),("reactivate-intent",&["reactivate","reinstate","reopen","restore"]),("refer",&["answer","question","goal","objective","project","task","issue","scenario","assumption","topic","report","document","source","specification"]),("prior-reference",&["earlier","prior","former","preceding"]),("previous-reference",&["previous","preceding","previously"]),("latest-reference",&["latest","recent","most recent"]),("current-reference",&["current","present","ongoing","currently","now"]),("assess-feasibility",&["feasible","possible","succeed","achieve","consequence","result","happen","work","follow"])];
fn lexical_senses(language:&str,form:&str,pos:&str,english:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<BTreeSet<String>,String>{
 if language=="en"{return Ok(english.original_candidates(form,pos,cancel)?.into_keys().collect());}
 let part=match pos{"v"=>"VERB","a"=>"ADJ","r"=>"ADV",_=>"NOUN"};
 Ok(dictionary.english_senses(language,form,Some(part),cancel)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect())
}
#[derive(Default)]
struct ContextConceptCache{anchors:BTreeMap<(String,String),BTreeSet<String>>,senses:BTreeMap<(String,String),BTreeSet<String>>,roles:BTreeMap<(String,String),BTreeMap<String,Value>>}
fn cached_senses(cache:&mut ContextConceptCache,language:&str,form:&str,pos:&str,english:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<BTreeSet<String>,String>{
 let key=(format!("{language}:{form}"),pos.into());if let Some(row)=cache.senses.get(&key){return Ok(row.clone());}let row=lexical_senses(language,form,pos,english,dictionary,cancel)?;if cache.senses.len()<512{cache.senses.insert(key,row.clone());}Ok(row)
}
fn concepts(language:&str,model:&control_language_structure::StructureModel,n:&Value,cache:&mut ContextConceptCache,english:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,memory:u64,cancel:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
 let part=match pos(n){"VERB"=>"v","NOUN"=>"n","ADJ"=>"a","ADV"=>"r",_=>return Ok(BTreeMap::new())};let key=(format!("{language}:{}",word(n).to_lowercase()),part.to_owned());if let Some(row)=cache.roles.get(&key){let mut result=row.clone();for value in result.values_mut(){value["sourceSpan"]=n["byteSpan"].clone();}return Ok(result);}
 let actual=super::super::source_lexical_forms::token_forms(model,n,memory/2)?;let mut forms=actual.iter().filter(|(_,r)|r["basis"]!="exact-original-surface").map(|(f,_)|f.clone()).collect::<BTreeSet<_>>();if forms.is_empty(){forms=actual.keys().cloned().collect();}
 let mut out=BTreeMap::new();for form in forms{let senses=cached_senses(cache,language,&form,part,english,dictionary,cancel)?;if senses.is_empty(){continue;}
  for(kind,anchors)in OPS{let mut overlaps=vec![];for a in anchors{let anchor_key=((*a).to_owned(),part.to_owned());if !cache.anchors.contains_key(&anchor_key){cache.anchors.insert(anchor_key.clone(),english.original_candidates(a,part,cancel)?.into_keys().collect());}let source=&cache.anchors[&anchor_key];let common=source.intersection(&senses).cloned().collect::<Vec<_>>();if !common.is_empty(){overlaps.push(json!({"anchor":a,"originalSynsetIds":common}));}}
   if !overlaps.is_empty(){out.insert(kind.into(),json!({"sourceLemma":form,"sourceSpan":n["byteSpan"],"sourceLanguage":language,"originalSenseOverlap":overlaps}));}
  }
 }
 if cache.roles.len()<256{cache.roles.insert(key,out.clone());}Ok(out)
}
fn source_reading(s:&Interaction,language:&str,model:&control_language_structure::StructureModel,g:&Value,interrupted_delivery:&Value,cache:&mut ContextConceptCache,english:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,memory:u64,work:usize,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|n|n["head"]==0)else{return Ok(None);};let Some(rid)=id(root)else{return Ok(None);};
 let question=s.text.trim_end().ends_with(['?','？'])||nodes.iter().any(|n|n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")));
 let imperative=pos(root)=="VERB"&&(!children(nodes,rid).any(|n|rel(n)=="nsubj")||root["tag"].as_str().is_some_and(|t|t.contains("Mood=Imp")));
 if !question&&!imperative{return Ok(None);}
 // This operation requires a matrix discourse operator, a recognized
 // contextual subordinate clause or a referential fragment. Check the
 // exact local structural roles first; unrelated nominal lexical scans
 // cannot produce an operator outside these scopes.
 let mut local_operation=false;
 for n in nodes.iter().filter(|n|id(n)==Some(rid)||n["head"].as_u64()==Some(rid)&&matches!(rel(n),"advmod"|"amod"|"obj"|"nsubj")){
  let roles=concepts(language,model,n,cache,english,dictionary,memory,cancel)?;if ["explain","reconsider","continue","compare","assess-feasibility","suspend-intent","cancel-intent","reactivate-intent"].iter().any(|k|roles.contains_key(*k)){local_operation=true;break;}
 }
 let possible_conditional=question&&(children(nodes,rid).any(|n|rel(n)=="advcl"&&matches!(pos(n),"VERB"|"ADV"|"ADJ"))||children(nodes,rid).any(|n|rel(n)=="mark")&&children(nodes,rid).any(|n|matches!(rel(n),"advmod"|"discourse"|"dep")&&n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int"))));
 let possible_fragment=question&&matches!(pos(root),"NOUN"|"PROPN"|"PRON"|"ADV"|"ADJ");
 // An unfamiliar lexical operation may modify a genuinely referenced
 // earlier question. Enter this path only with actual source matrix
 // and contextual reference morphology; unrelated ordinary verbs are
 // left to the common parser and execution authority is never inferred.
 let possible_unknown_operator=question&&pos(root)=="VERB"&&!local_operation&&nodes.iter().any(|n|{
  let tag=n["tag"].as_str().unwrap_or("");let actual_deictic=matches!(pos(n),"PRON"|"DET"|"ADV")&&(tag.contains("PronType=Dem")||tag.contains("PronType=Prs")&&tag.contains("Person=3"));
  let actual_reference_modifier=matches!(pos(n),"ADJ"|"ADV")&&matches!(rel(n),"amod"|"advmod")&&nodes.iter().any(|head|head["id"]==n["head"]&&matches!(pos(head),"NOUN"|"PROPN"));
  actual_deictic||actual_reference_modifier
 });
 if !local_operation&&!possible_conditional&&!possible_fragment&&!possible_unknown_operator{return Ok(None);}
 let conditional=if possible_conditional{match super::super::composed_scope::contextual_guard_readings(s,model,g,memory/2,work,cancel){Ok(Some(v))=>v,Ok(None)=>return Ok(None),Err(e)if e=="E_SCOPE_COMPOSITION_BOUND"=>return Err("E_RESOURCE: original contextual guard composition grant".into()),Err(e)=>return Err(e)}}else{Value::Null};
 let guard_ids=conditional["actualOriginalGuardTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
 let mut operators=BTreeMap::new();let mut reference_tokens=vec![];let mut deictic=false;let mut explicit_previous=false;let mut temporal_qualifiers=BTreeMap::<String,Value>::new();let mut nominal_spans=vec![];
 for n in nodes.iter().filter(|n|id(n).is_some_and(|i|!guard_ids.contains(&i))){
  let mut generic_nominal=false;
  if n["tag"].as_str().is_some_and(|t|t.contains("PronType=Dem")||pos(n)=="PRON"&&t.contains("PronType=Prs")&&t.contains("Person=3"))||language=="en"&&pos(n)=="PRON"&&matches!(word(n).to_ascii_lowercase().as_str(),"it"|"they"|"them"|"this"|"that"|"those"){deictic=true;reference_tokens.push(json!({"sourceSpan":n["byteSpan"],"sourceText":word(n),"role":"demonstrative-reference"}));}
  if n["tag"].as_str().is_some_and(|t|t.contains("Poss=Yes"))&&pos(n)=="DET"{reference_tokens.push(json!({"sourceSpan":n["byteSpan"],"sourceText":word(n),"role":"possessive-reference"}));}
  if matches!(pos(n),"VERB"|"ADV"|"ADJ"|"NOUN"){
   let roles=concepts(language,model,n,cache,english,dictionary,memory,cancel)?;generic_nominal=roles.contains_key("refer")||id(n)==Some(rid)&&!roles.is_empty();
   for(k,v)in roles{if k=="refer"{reference_tokens.push(v);}else if matches!(k.as_str(),"prior-reference"|"previous-reference"|"latest-reference"|"current-reference"){
    // The acquired temporal adjective/adverb must qualify a reference or
    // the matrix operation, rather than a new independent event clause.
    let coordinated=if rel(n).split(':').next()==Some("conj"){if let Some(head)=nodes.iter().find(|h|h["id"]==n["head"]&&h["head"].as_u64()==Some(rid)&&matches!(pos(h),"ADJ"|"ADV")){let parent=concepts(language,model,head,cache,english,dictionary,memory,cancel)?;parent.keys().any(|key|matches!(key.as_str(),"prior-reference"|"previous-reference"|"latest-reference"|"current-reference"))&&id(n).is_some_and(|i|children(nodes,i).any(|marker|rel(marker)=="cc"&&super::super::composed_scope::original_operator(language,marker)==Some("all")))}else{false}}else{false};let attaches=coordinated||n["head"].as_u64()==Some(rid)||id(n)==Some(rid)||nodes.iter().any(|head|head["id"]==n["head"]&&matches!(pos(head),"NOUN"|"PROPN")&&matches!(rel(n),"amod"|"advmod"));if attaches{explicit_previous|=matches!(k.as_str(),"prior-reference"|"previous-reference");temporal_qualifiers.insert(k,v.clone());reference_tokens.push(v);}
   }else if id(n)==Some(rid)||n["head"].as_u64()==Some(rid)&&matches!(rel(n),"advmod"|"amod"|"obj"|"nsubj"){operators.insert(k,v);}}

  }
  if matches!(pos(n),"NOUN"|"PROPN")&&!matches!(rel(n),"compound"|"flat"|"fixed"){
   let Some(i)=id(n)else{continue;};let ids=subtree(nodes,i).difference(&guard_ids).copied().collect::<BTreeSet<_>>();if nodes.iter().any(|q|id(q).is_some_and(|j|ids.contains(&j))&&pos(q)=="VERB"){continue;}
   if let Some((a,b))=span(nodes,&ids,&s.text){let mut components=vec![];for q in nodes.iter().filter(|q|id(q).is_some_and(|j|ids.contains(&j))){let tag=q["tag"].as_str().unwrap_or("");if (matches!(pos(q),"DET"|"PUNCT")&&!tag.contains("PronType=Tot")&&!tag.contains("PronType=Neg")&&!tag.contains("Poss=Yes"))||rel(q)=="case"||generic_nominal&&id(q)==Some(i){continue;}if generic_nominal&&matches!(pos(q),"ADJ"|"ADV"){let roles=concepts(language,model,q,cache,english,dictionary,memory,cancel)?;if ["prior-reference","previous-reference","latest-reference","current-reference"].iter().any(|k|roles.contains_key(*k)){continue;}}components.push(json!({"text":word(q),"span":q["byteSpan"],"role":q["relation"],"partOfSpeech":q["partOfSpeech"]}));}let content=normalize(&components.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(" "));nominal_spans.push(json!({"originalText":s.text.get(a..b),"sourceSpan":[a,b],"head":word(n),"originalPartOfSpeech":pos(n),"genericContextReference":generic_nominal&&content.is_empty(),"actualNominalContentLabel":content,"actualOriginalContentComponents":components,"genericHeadRemovedForTopicQualifier":generic_nominal,"originalNominalSynsets":cached_senses(cache,language,&word(n).to_lowercase(),"n",english,dictionary,cancel)?}));}
  }
 }

 let prior=temporal_qualifiers.contains_key("prior-reference")||temporal_qualifiers.contains_key("previous-reference");let latest=temporal_qualifiers.contains_key("latest-reference");let current=temporal_qualifiers.contains_key("current-reference");let temporal_pair=if prior&&current&&!latest&&operators.contains_key("compare")&&operators.keys().all(|v|v=="compare")&&conditional.is_null(){temporal_qualifiers.get("previous-reference").or_else(||temporal_qualifiers.get("prior-reference")).zip(temporal_qualifiers.get("current-reference")).filter(|(a,b)|a["sourceSpan"]!=b["sourceSpan"]&&[a,b].into_iter().all(|r|r["sourceSpan"].is_array()&&r["originalSenseOverlap"].as_array().is_some_and(|v|!v.is_empty()))).map(|(a,b)|json!({"actualEarlierAssessmentReferenceWitness":a,"actualSubsequentAssessmentReferenceWitness":b,"actualAssessmentEndpointsNotSeparateGoalIdentities":true,"actualNoPhysicalTimeInferred":true})).unwrap_or_default()}else{Value::Null};if [prior,latest,current].into_iter().filter(|x|*x).count()>1&&temporal_pair.is_null(){return Ok(None);}let temporal=if temporal_pair.is_object(){"paired-assessment-comparison"}else if temporal_qualifiers.contains_key("previous-reference"){"previous"}else if prior{"prior"}else if latest{"latest"}else if current{"current"}else{"unspecified"};
 let referential_fragment=operators.is_empty()&&conditional.is_null()&&question&&(deictic||explicit_previous||temporal!="unspecified")&&!reference_tokens.is_empty()&&!nodes.iter().any(|n|pos(n)=="VERB"&&n["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Fin")))&&matches!(pos(root),"NOUN"|"PROPN"|"PRON"|"ADV"|"ADJ");
 let mut unknown_operation=Value::Null;
 if operators.is_empty()&&conditional.is_null()&&!referential_fragment{
  // Exact contextual reference, not mere unknown-word detection,
  // qualifies a missing operation meaning. The lexical inventory may
  // be empty (a genuinely new lexeme) and is retained as such.
  if !possible_unknown_operator||(!explicit_previous&&temporal=="unspecified"&&!(deictic&&reference_tokens.iter().any(|r|r["originalSenseOverlap"].as_array().is_some_and(|v|!v.is_empty())))){return Ok(None);}
  let Some((a,b))=root["byteSpan"][0].as_u64().zip(root["byteSpan"][1].as_u64()).and_then(|(a,b)|usize::try_from(a).ok().zip(usize::try_from(b).ok()))else{return Ok(None);};
  let Some(raw)=s.text.get(a..b).filter(|v|*v==word(root))else{return Ok(None);};
  let forms=super::super::source_lexical_forms::token_forms(model,root,memory/2)?;
  let mut senses=BTreeSet::new();for form in forms.keys(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original unfamiliar contextual operation".into());}senses.extend(cached_senses(cache,language,form,"v",english,dictionary,cancel)?);}
  let mut categories=vec![];
  // A known independent operation is not an unfamiliar discourse verb
  // merely because the existing continuation vocabulary lacks it.
  // Read actual original lexical category records; if any retained
  // source sense concerns a different operation family, preserve that
  // reading on the general original-action/understanding path.
  for sense in &senses{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: contextual lexical operation family".into());}
   let Some(record)=english.original_concept(sense,cancel)?else{return Ok(None);};let Some(file)=record["originalSynset"]["sourceFile"].as_str()else{return Ok(None);};
   if !matches!(file.rsplit('/').next().unwrap_or(""),"verb.cognition.json"|"verb.communication.json"){return Ok(None);}
   categories.push(json!({"actualOriginalSynset":sense,"actualOriginalLexicalFamilySourceFile":file,"actualOriginalLexicalFamilySourceSha256":record["originalSynsetFileSha256"],"actualOriginalLexicalSourceRoot":record["sourceRoot"]}));
  }
  unknown_operation=json!({"actualOriginalUnknownMatrixToken":root,"actualOriginalUnknownOperatorByteSpan":[a,b],"actualOriginalUnknownOperatorSurface":raw,"actualOriginalAcquiredStructuralLexicalForms":forms,"actualCompleteOriginalLexicalSenseInventory":senses,"actualIndependentlyReopenedContextualLexicalFamilyWitnesses":categories,"actualOriginalSourceLanguage":language,"actualOriginalSourceStructureRevision":model.revision,"actualUnknownOperationMeaningUnresolved":true,"actualNoContextualOperationInferredFromUnknownWordAlone":true,"externalEffectsAuthorized":false});
 }
 // Existing bare queries and actual new objectives stay on their ordinary
 // routes; continuation must contain acquired reference or explicit context.
 // Actual reviewed interruption can supply the original prior
 // referent for an acquired native continuation operator even when the
 // owner needs only a short utterance. This is discourse context, not
 // a lexical shortcut or authority to repeat an old command.
 let delivery_reference=operators.contains_key("continue")&&conditional.is_null()&&matches!(temporal,"unspecified"|"current")&&interrupted_delivery["actualInterruptedNativeSemanticFrontierDigest"].is_string()&&
   nominal_spans.iter().all(|n|n["genericContextReference"]==true||n["actualNominalContentLabel"].as_str().unwrap_or("").is_empty());
 let contract=control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null);
 if unknown_operation.is_object()&&contract["candidateObligations"].as_array().is_none_or(|rows|rows.iter().any(|r|r["directiveMorphology"]==true||r["negativeDirectiveSignal"]==true)){return Ok(None);}
 let target_content=if !operators.is_empty(){super::proposition_alignment::target_content(&contract,rid,language)}else{None};
 let target_ids=target_content.as_ref().map(|r|r["actualOriginalReferentialContentTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>()).unwrap_or_default();
 let matrix=contract["originalStructuralScopeGraph"]["clauses"].as_array().into_iter().flatten().find(|r|r["clauseTokenId"].as_u64()==Some(rid)).cloned().unwrap_or(Value::Null);
 let polarity=matrix["localOperatorWitnesses"].as_array().into_iter().flatten().filter(|r|conditional["actualImplicitMatrixProposition"]!=true&&r["nearestClauseTokenId"].as_u64()==Some(rid)&&r["scopeKindCandidate"]!="nominal-restriction"&&r["candidateOperatorFamilies"].as_array().is_some_and(|v|v.iter().any(|k|k=="negative-polarity"))).cloned().collect::<Vec<_>>();let matrix_negated=!polarity.is_empty();let matrix_negation_scope_unresolved=polarity.iter().any(|r|r["scopeKindCandidate"]!="predicate-or-auxiliary");
 // A bare feasibility/consequence question with a complete original
 // guard and no independent entity can refer to the current exact issue
 // even without a demonstrative. An arbitrary new action verb cannot.
 let implicit_conditional_reference=!conditional.is_null()&&(operators.contains_key("assess-feasibility")||conditional["actualImplicitMatrixProposition"]==true)&&nominal_spans.iter().all(|n|n["genericContextReference"]==true||n["actualNominalContentLabel"].as_str().unwrap_or("").is_empty());
 if !deictic&&!explicit_previous&&reference_tokens.is_empty()&&!delivery_reference&&target_content.is_none()&&!implicit_conditional_reference{return Ok(None);}
 // Every matrix content token must be accounted for by its actual
 // discourse operator, exact topic/reference, acquired grammatical
 // force or an independently represented embedded original target.
 let matrix_ids=nodes.iter().filter_map(id).filter(|i|!guard_ids.contains(i)).collect::<BTreeSet<_>>();
 let token_spans=|n:&Value,rows:&[Value]|rows.iter().any(|r|r["sourceSpan"][0].as_u64().zip(r["sourceSpan"][1].as_u64()).zip(n["byteSpan"][0].as_u64().zip(n["byteSpan"][1].as_u64())).is_some_and(|((a,b),(x,y))|a<=x&&y<=b));
 let mut accounted=BTreeSet::new();for n in nodes.iter().filter(|n|id(n).is_some_and(|i|matrix_ids.contains(&i))){let Some(i)=id(n)else{continue;};let tag=n["tag"].as_str().unwrap_or("");let source_operator=operators.values().any(|r|r["sourceSpan"]==n["byteSpan"]);let nominal=token_spans(n,&nominal_spans);let reference=token_spans(n,&reference_tokens);let structural=pos(n)=="PUNCT"||matches!(rel(n),"aux"|"cop"|"case"|"det"|"mark")&&matches!(pos(n),"AUX"|"ADP"|"PART"|"DET"|"SCONJ")||matches!(pos(n),"PRON"|"DET"|"ADV")&&tag.contains("PronType=Int")||pos(n)=="PRON"&&(tag.contains("Person=1")||tag.contains("Person=2"))||pos(n)=="PART"&&tag.contains("Polarity=Neg")||polarity.iter().any(|r|r["originalOperator"]["tokenId"].as_u64()==Some(i));
  if source_operator||nominal||reference||target_ids.contains(&i)||structural||referential_fragment&&i==rid||delivery_reference&&i==rid||unknown_operation.is_object()&&i==rid{accounted.insert(i);}
 }
 if accounted!=matrix_ids{return Ok(None);}
 if nodes.iter().any(|n|n["head"].as_u64()==Some(rid)&&matches!(rel(n),"advcl"|"ccomp"|"xcomp")&&pos(n)=="VERB"&&id(n).is_some_and(|i|!guard_ids.contains(&i)&&!target_ids.contains(&i))){return Ok(None);}
 // Distinct independently acquired operation senses attached to the
 // same exact matrix token are ambiguity, not a reason to discard the
 // whole request. Distinct original operator tokens may instead encode
 // separate obligations; leave those to the common whole-source path.
 let mut positive_operations=BTreeSet::<String>::new();
 if !conditional.is_null(){
  let distinct=operators.keys().filter(|key|key.as_str()!="assess-feasibility").collect::<BTreeSet<_>>();
  // A conditional guard does not resolve independently competing matrix
  // meanings. Preserve the existing common conditional scope fallback.
  if distinct.len()>1{return Ok(None);}positive_operations.insert("hypothetical-reconsideration".into());
 }
 else{for key in operators.keys(){let op=if key=="assess-feasibility"{"reconsider"}else{key.as_str()};if matches!(op,"compare"|"explain"|"reconsider"|"continue"|"suspend-intent"|"cancel-intent"|"reactivate-intent"){positive_operations.insert(op.into());}}}
 if positive_operations.is_empty(){if referential_fragment{positive_operations.insert("continue".into());}
 else if unknown_operation.is_object(){
  // These are actual existing *read-only* contextual operation
  // possibilities offered for owner clarification, not lexical senses
  // inferred for the unfamiliar root. No task/goal execution joins.
  positive_operations.extend(["explain".to_owned(),"reconsider".to_owned()]);
 }else{return Ok(None);}}
 if positive_operations.len()>1{
  let spans=operators.values().filter_map(|row|row["sourceSpan"].as_array()).map(|r|json!(r).to_string()).collect::<BTreeSet<_>>();
  if !unknown_operation.is_object()&&(spans.len()!=1||!conditional.is_null()){return Ok(None);}
 }
 let positive_op=positive_operations.iter().next().cloned().unwrap_or_default();
 if unknown_operation.is_object()&&matrix_negated{return Ok(None);}
 let op=if matrix_negated{if imperative&&!question&&conditional.is_null()&&!matrix_negation_scope_unresolved{"withhold-context-operation".into()}else{"clarify-negated-context-operation".into()}}else if positive_operations.len()>1{"source-context-operation-ambiguous".into()}else{positive_op.clone()};
 Ok(Some(json!({"operation":op,"sourceLanguage":language,"acquiredOperationWitnesses":operators,"sourceReferenceTokens":reference_tokens,"sourceDeicticReference":deictic,"explicitPriorReference":explicit_previous,"temporalReferenceScope":temporal,"actualOriginalPairedTemporalAssessmentReferences":temporal_pair,"acquiredTemporalReferenceWitnesses":temporal_qualifiers,"sourceNominalSpans":nominal_spans,"conditional":conditional,"originalStructure":g,"originalSourceObligationContract":contract,"actualPropositionalReferenceContent":target_content,"actualMatrixTokenScopeComplete":true,"actualOriginalMatrixTokenIds":matrix_ids,"actualMatrixNegated":matrix_negated,"actualMatrixNegationScopeUnresolved":matrix_negation_scope_unresolved,"actualOriginalMatrixPolarityWitnesses":polarity,"actualPositiveMatrixOperation":if positive_operations.len()==1{json!(positive_op)}else{Value::Null},"actualCompetingMatrixOperationAlternatives":positive_operations,"actualOriginalUnknownMatrixOperation":unknown_operation,"actualOperationCandidatesAreOwnerReviewProposals":unknown_operation.is_object(),"actualMatrixOperationMeaningUnresolved":unknown_operation.is_object(),"actualOriginalContextQuestionForce":question,"actualOriginalContextImperativeForce":imperative,"actualImplicitConditionalReference":implicit_conditional_reference,"sourceReferentialFragment":referential_fragment,"actualImplicitFragmentOperationUnchosen":referential_fragment&&operators.is_empty(),"actualInterruptedNativeSemanticDelivery":if delivery_reference{interrupted_delivery.clone()}else{Value::Null},"wholeOriginalMeaningNotAssumed":true})))
}
pub(super) fn eligibility(op:&str,row:&Value)->bool{if matches!(op,"suspend-intent"|"cancel-intent"|"reactivate-intent"){return matches!(row["kind"].as_str(),Some("question"|"goal"|"task"|"conditional-goal"));}if matches!(op,"withhold-context-operation"|"clarify-negated-context-operation"){return matches!(row["kind"].as_str(),Some("question"|"goal"|"task"|"conditional-goal"|"document-question"));}if row["kind"]=="document-question"{return matches!(op,"explain"|"reconsider"|"continue");}if row["kind"]=="conditional-goal"{return matches!(op,"explain"|"reconsider"|"continue"|"compare");}match op{"explain"=>matches!(row["kind"].as_str(),Some("question"|"goal"|"task")),"hypothetical-reconsideration"=>row["kind"]=="question"||row["kind"]=="goal","compare"=>matches!(row["kind"].as_str(),Some("question"|"goal"|"task"|"scenario")),_=>matches!(row["kind"].as_str(),Some("question"|"goal"|"task"))}}
pub(super) fn contextual_rows(s:&Interaction)->Vec<Value>{
 if registered_utterance(&s.source){return rows(s);}
 if super::super::super::meaning_context::ephemeral_elysium_context(s).is_none(){return vec![];}
 let mut projected=discourse_purpose::live_contextual_inquiry_projection(s);projected.extend(goal_deliberation::live_goal_projection(s));projected.extend(conditional_goal::live_projection(s));
 // Ordinary native source-derived pure computations have their own
 // retained exact objective, not always a separate semantic goal agenda
 // node. Expose that original same-lease target to the common selector;
 // merge only an exact matching existing owner source statement.
 if let Some(pending)=crate::cognition::workspace::autonomous_goal_dialogue::live_pending_pure_goal_projection(s).filter(|r|r["originalSource"].as_str().is_some_and(|source|super::super::conversation_graph::live_source_is_current(s,source))){
  if let Some(row)=projected.iter_mut().find(|r|matches!(r["kind"].as_str(),Some("goal"|"task"))&&r["originalSource"]==pending["originalSource"]&&r["originalText"]==pending["originalText"]&&r["originalTextSha256"]==pending["originalTextSha256"]){
   for field in ["actualLivePendingPureGoalLease","actualPendingPureGoalRecordDigest","actualPendingPureGoalProjectionOnly","actualCurrentPurpose","externalEffectsAuthorized"]{row[field]=pending[field].clone();}
  }else{projected.push(pending);}
 }
 for row in &mut projected{
  row["entities"]=json!(entities(row["conditions"].as_array().map(Vec::as_slice).unwrap_or(&[])));
  if row["kind"]=="goal"{if let Some(source)=row["originalSource"].as_str(){if let Some(goal)=goal_deliberation::guarded_goal_record(s,source,&row["identity"]){row["originalSourceObligationContract"]=super::source_components::goal_contract(s,&goal);}}}
  else if row["kind"]=="question"{if let Some(q)=row["identity"].as_str().and_then(|id|discourse_purpose::query_identity(s,id)).filter(|q|q["digest"]==row["actualRetainedInquiryDigest"]&&q["originalSource"]==row["originalSource"]){row["originalSourceObligationContract"]=q["query"]["sourceObligationContract"].clone();}}
  // Only for the current volatile cursor. No durable intent record,
  // membership, or independent qualification is established.
  if let Ok(pin)=digest("control.source-live-intent-read-only-projection",row){row["digest"]=json!(pin);}
 }
 projected
}
type NominalPair=(String,String,String,String);
fn candidate_frontier_pin(s:&Interaction,witness:&Value)->Result<String,String>{digest("control.contextual-nominal-frontier/1",&json!({"actualOriginalSource":s.source,"actualOriginalTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalProject":super::super::super::meaning_context::project_identity(s),"actualOriginalLease":super::super::super::meaning_context::ephemeral_elysium_context(s),"actualOriginalKnowledgeRevision":s.knowledge.revision,"actualOriginalReferenceWitness":witness}))}
fn open_candidate_frontier(s:&Interaction,witness:&Value)->Result<BTreeMap<NominalPair,Option<Value>>,String>{
 let saved=&s.answers["actualContextualNominalCandidateFrontier"];if saved["actualSourcePin"].as_str()!=Some(candidate_frontier_pin(s,witness)?.as_str())||saved["schema"]!="asterion.control.contextual-nominal-candidate-frontier/1"{return Ok(BTreeMap::new());}
 let rows=saved["rows"].as_array().ok_or("E_SCOPE: original contextual nominal frontier rows")?;if saved["actualRowsDigest"].as_str()!=Some(digest("control.contextual-nominal-frontier-rows",&saved["rows"])?.as_str()){return Err("E_INTEGRITY: original contextual nominal pair frontier changed".into());}
 let mut memo=BTreeMap::new();for row in rows{let pair:NominalPair=decode(&row["pair"],"original contextual nominal pair")?;let proof:Option<Value>=decode(&row["proof"],"original contextual nominal pair proof")?;if memo.insert(pair,proof).is_some(){return Err("E_INTEGRITY: original contextual nominal pair repeated".into());}}Ok(memo)
}
fn save_candidate_frontier(s:&mut Interaction,witness:&Value,memo:&BTreeMap<NominalPair,Option<Value>>)->Result<(),String>{
 let rows=json!(memo.iter().map(|(key,proof)|json!({"pair":key,"proof":proof})).collect::<Vec<_>>());let pin=candidate_frontier_pin(s,witness)?;let rows_digest=digest("control.contextual-nominal-frontier-rows",&rows)?;if !s.answers.is_object(){s.answers=json!({});}s.answers["actualContextualNominalCandidateFrontier"]=json!({"schema":"asterion.control.contextual-nominal-candidate-frontier/1","actualSourcePin":pin,"actualRowsDigest":rows_digest,"rows":rows,"actualLexicalCandidatesNotReferenceIdentities":true,"actualOriginalInteractionOnly":true,"externalEffectsAuthorized":false});Ok(())
}
fn original_context_nominal(s:&Interaction,witness:&Value,n:&Value)->Option<String>{
 let(a,b)=n["sourceSpan"][0].as_u64().zip(n["sourceSpan"][1].as_u64())?;let original=s.text.get(a as usize..b as usize)?;if n["originalText"].as_str()!=Some(original){return None;}
 if n["genericHeadRemovedForTopicQualifier"]!=true{return Some(original.to_owned());}
 // A generic "the question concerning ..." may have a separate topic
 // constituent. Retain its exact contiguous source phrase, never rebuild
 // the qualifier by dropping internal connectors or juxtaposing words.
 let parts=n["actualOriginalContentComponents"].as_array()?;let mut ranges=parts.iter().map(|r|r["span"][0].as_u64().zip(r["span"][1].as_u64())).collect::<Option<Vec<_>>>()?;ranges.sort_unstable();let x=ranges.first()?.0;let y=ranges.last()?.1;if x<a||y>b{return None;}
 for token in witness["originalStructure"]["tokens"].as_array().into_iter().flatten(){let Some((u,v))=token["byteSpan"][0].as_u64().zip(token["byteSpan"][1].as_u64())else{return None;};if u>=x&&v<=y&&!ranges.contains(&(u,v))&&!matches!(pos(token),"ADP"|"DET"|"PART"|"PUNCT"){return None;}}
 Some(s.text.get(x as usize..y as usize)?.to_owned())
}
fn candidates(s:&Interaction,witness:&Value,english:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,lexical_memo:&mut BTreeMap<NominalPair,Option<Value>>,work:&mut u64,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let op=witness["operation"].as_str().unwrap_or("");let interrupted_goal=witness["actualInterruptedNativeSemanticDelivery"]["actualOriginalInterruptedGoalSource"].as_str();let matrix_ids=witness["actualOriginalMatrixTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();let matrix_text=witness["originalStructure"]["tokens"].as_array().into_iter().flatten().filter(|n|id(n).is_some_and(|i|matrix_ids.contains(&i))).map(word).collect::<Vec<_>>().join(" ");let raw=normalize(if matrix_ids.is_empty(){&s.text}else{&matrix_text});let tokens=raw.split_whitespace().collect::<Vec<_>>();let live=!registered_utterance(&s.source);let candidates=contextual_rows(s);let active=if live{candidates.iter().filter(|r|r["actualCurrentPurpose"]==true).map(|r|r["identity"].clone()).collect::<Vec<_>>()}else{s.discourse[FIELD]["currentIntentIdentities"].as_array().cloned().unwrap_or_default()};
 let stack=if live{vec![]}else{s.discourse[FIELD]["topicStack"].as_array().cloned().unwrap_or_default()};let chronology=super::super::conversation_graph::retained_source_order(s);let temporal=witness["temporalReferenceScope"].as_str().unwrap_or("unspecified");let active_positions=candidates.iter().filter(|r|active.contains(&r["identity"])).filter_map(|r|r["originalSource"].as_str().and_then(|src|chronology.iter().position(|v|v==src))).collect::<Vec<_>>();let anchor=active_positions.iter().copied().min().or_else(||(!chronology.is_empty()).then_some(0));let mut exact=vec![];let mut interrupted=vec![];let mut recent=vec![];let mut prior=vec![];let mut lexical_proposals=vec![];let mut memo_extent=0u64;for(key,proof)in lexical_memo.iter(){memo_extent=memo_extent.saturating_add(crate::cognition::workspace::serialized_extent(&json!([key,proof]))?.saturating_mul(4));}if memo_extent>memory/8{return Err("E_RESOURCE: contextual nominal candidate frontier memory".into());}let source_language=witness["sourceLanguage"].as_str().unwrap_or("");
 let paired=assessment_compare::paired(witness);for row in candidates.into_iter().filter(|r|eligibility(op,r)){
  if paired&&!matches!(row["kind"].as_str(),Some("goal"|"task"|"conditional-goal")){continue;}
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original contextual nominal reference inventory".into());}let target_language=row["originalSourceLanguage"].as_str().unwrap_or("");let same_language=source_language==target_language&&!target_language.is_empty();
  let entities=row["entities"].as_array().into_iter().flatten().filter_map(Value::as_str).map(normalize).filter(|v|!v.is_empty()).collect::<Vec<_>>();
  let overlap=entities.iter().filter(|name|same_language&&{let words=name.split_whitespace().collect::<Vec<_>>();!words.is_empty()&&tokens.windows(words.len()).any(|w|w==words.as_slice())}).cloned().collect::<Vec<_>>();
  let label=normalize(row["originalText"].as_str().unwrap_or(""));let label_words=label.split_whitespace().collect::<Vec<_>>();let named=row["originalSourceObligationContract"]["sourceComponentContracts"].is_null()&&same_language&&!label_words.is_empty()&&tokens.windows(label_words.len()).any(|w|w==label_words.as_slice());
  let current=active.iter().any(|v|v==&row["identity"]);let position=row["originalSource"].as_str().and_then(|src|chronology.iter().position(|v|v==src));
  // Earlier/later is relative to verified conversational source order. If
  // the retained graph no longer contains an ordering witness, do not infer
  // chronology from lexical affinity, task identity or hash ordering.
  let eligible_time=match temporal{"current"=>current,"prior"|"previous"=>!current&&position.is_some_and(|p|anchor.is_some_and(|a|p>a)),"latest"=>position.is_some(),_=>true};if !eligible_time{continue;}
  let topic=stack.iter().any(|v|v["identity"]==row["identity"]);
  let mut new_nominal=vec![];let mut lexical_matches=vec![];let mut exact_document_topics=vec![];
  // Reopen actual component source pins instead of treating synthesized
  // multi-turn headings as original bytes in a single language.
  let original_mentions=original_nominal_mentions(s,&row);
  let mut retained_labels=entities.iter().map(|e|(e.clone(),e.clone(),target_language.to_owned(),json!({"retainedSemanticParticipant":e,"canonicalLabelNotOriginalSourceSurface":true}))).collect::<Vec<_>>();
  for m in original_mentions{if let Some(((value,raw),language))=m["normalizedContentLabel"].as_str().filter(|v|!v.is_empty()).zip(m["exactOriginalText"].as_str()).zip(m["actualOriginalNominalSourceLanguage"].as_str()){retained_labels.push((value.to_owned(),raw.to_owned(),language.to_owned(),m));}}
  for n in witness["sourceNominalSpans"].as_array().into_iter().flatten().filter(|n|n["genericContextReference"]!=true){
   let phrase=normalize(n["actualNominalContentLabel"].as_str().unwrap_or(""));if phrase.is_empty(){continue;}let Some(original_phrase)=original_context_nominal(s,witness,n)else{new_nominal.push(n.clone());continue;};
   // A new hypothetical clause is represented separately, not silently
   // consumed as a qualifier of the earlier objective.

   let original_label=normalize(&original_phrase);let words=original_label.split_whitespace().collect::<Vec<_>>();let source_words=label.split_whitespace().collect::<Vec<_>>();let exact_span=!words.is_empty()&&source_words.windows(words.len()).any(|w|w==words.as_slice());
   let exact_language=same_language;
   let exact_nominals=retained_labels.iter().filter(|(label,raw,language,_)|source_language==language.as_str()&&label==&phrase&&normalize(raw)==normalize(&original_phrase)).map(|(_,raw,language,target)|json!({"originalReference":n,"actualRetainedFullNominalRole":target,"actualOriginalWholeNominalSurface":raw,"actualOriginalNominalSourceLanguage":language,"exactWholeNominalLabel":phrase,"notEntityIdentity":true})).collect::<Vec<_>>();if !exact_nominals.is_empty(){exact_document_topics.extend(exact_nominals);continue;}
   // Legacy document questions may not retain a grammar contract. The
   // entire normalized content phrase, not just its head, must occur in
   // the original question bytes. This is topic evidence only.
   if exact_span&&exact_language&&row["kind"]=="document-question"{exact_document_topics.push(json!({"originalReference":n,"exactPriorOriginalQuestionWholePhrase":phrase,"notEntityIdentity":true}));continue;}
   let mut mapped=vec![];if !matches!(source_language,"en"|"fr"|"de"|"ja"){new_nominal.push(n.clone());continue;}
   for (target,target_raw,component_language,target_origin) in &retained_labels{if !matches!(component_language.as_str(),"en"|"fr"|"de"|"ja"){continue;}let target_language=component_language.as_str();if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original contextual multilingual nominal alignment".into());}let key=(source_language.to_owned(),original_phrase.clone(),target_language.to_owned(),target_raw.clone());
    if !lexical_memo.contains_key(&key){if *work==0{return Err("E_RESOURCE: contextual nominal pair work incomplete".into());}*work-=1;
     // Exact same-language labels were handled above. Cross-language
     // and newly phrased references use the one actual dependency
     // hierarchy alignment rather than English-only or word-overlap
     // guesses. Whole-phrase lexical overlap remains a proposal only.
     let proof=cross_context_correction::nominal_equivalence_between_measured(source_language,target_language,&original_phrase,target_raw,dictionary,english,work,cancel)?;
     let extent=crate::cognition::workspace::serialized_extent(&json!([key,proof]))?.saturating_mul(4);if memo_extent.saturating_add(extent)>memory/8{return Err("E_RESOURCE: contextual nominal pair frontier memory".into());}memo_extent=memo_extent.saturating_add(extent);lexical_memo.insert(key.clone(),proof);}
    if let Some(proof)=lexical_memo[&key].as_ref().filter(|p|p["fullLexicalComponentCoverage"]==true&&p["uniqueComponentRoleAlignment"]==true||p["actualOriginalWholePhraseConceptAlternatives"].as_array().is_some_and(|v|!v.is_empty())&&p["actualSourceHeadsAligned"]==true){mapped.push(json!({"newSourceMention":n,"retainedSourceTopicLabel":target,"actualRetainedNominalOrigin":target_origin,"originalSourceLanguages":[source_language,target_language],"actualWholePhraseLexicalEvidence":proof,"actualFullNominalDependencyAssignmentQualified":proof["fullLexicalComponentCoverage"]==true&&proof["uniqueComponentRoleAlignment"]==true,"requiresOwnerConfirmation":true,"referenceIdentityNotEstablished":true}));}
   }
   if mapped.is_empty(){new_nominal.push(n.clone());}else{lexical_matches.extend(mapped);}
  }
  if !new_nominal.is_empty()&&(op!="compare"||paired){continue;}
  let evidence=json!({"record":row,"exactSourceEntityReferences":overlap,"exactPriorOriginalText":named,"exactDocumentQuestionTopicReferences":exact_document_topics,"currentSelectedTopic":current,"previouslySelectedTopic":topic,"sourceLexicalTopicProposals":lexical_matches,"actualRetainedConversationPosition":position,"temporalReferenceScope":temporal,"activeAnchorPosition":anchor,"conversationOrderNotWorldEventChronology":true,"lexicalSimilarityNotIdentity":true});
  if !lexical_matches.is_empty(){lexical_proposals.push(evidence);}else if named||!overlap.is_empty()||!exact_document_topics.is_empty(){exact.push(evidence);}else if op=="continue"&&interrupted_goal.is_some_and(|root|row["originalSource"]==root){interrupted.push(evidence);}else if current&&(witness["sourceDeicticReference"]==true||witness["actualImplicitPragmaticDemandReference"]==true||witness["actualImplicitConditionalReference"]==true||temporal=="current"||paired){recent.push(evidence);}else if topic||witness["explicitPriorReference"]==true||temporal=="latest"{prior.push(evidence);}
 }
 let mut result=if !exact.is_empty(){exact}else if !interrupted.is_empty(){interrupted}else if !recent.is_empty(){recent}else if !lexical_proposals.is_empty(){lexical_proposals}else if !paired&&(witness["explicitPriorReference"]==true||temporal=="latest"){prior}else{vec![]};
 if (matches!(temporal,"previous"|"latest")||live&&temporal=="unspecified"&&(witness["sourceDeicticReference"]==true||witness["actualImplicitConditionalReference"]==true)&&result.iter().all(|r|r["currentSelectedTopic"]==true&&r["exactSourceEntityReferences"].as_array().is_none_or(|v|v.is_empty())&&r["exactPriorOriginalText"]==false&&r["exactDocumentQuestionTopicReferences"].as_array().is_none_or(|v|v.is_empty())))&&op!="compare"{if let Some(nearest)=result.iter().filter_map(|r|r["actualRetainedConversationPosition"].as_u64()).min(){result.retain(|r|r["actualRetainedConversationPosition"].as_u64()==Some(nearest));}}
 // Task and goal may be two views of the same original source. Prefer the
 // goal's actual native transition route when the requested operation is
 // deliberation, rather than inventing a duplicate project.
 result.sort_by_key(|r|(r["record"]["kind"]!="goal",r["record"]["originalSource"].to_string(),r["record"]["identity"].to_string()));
 // A shared utterance ID alone is not shared objective identity. Only
 // coalesce task/goal views that reproduce the same exact original text
 // and actual condition inventory, never distinct same-source siblings.
 let equivalent=|a:&Value,b:&Value|{
  if a["identity"]==b["identity"]&&a["kind"]==b["kind"]&&a["originalSource"]==b["originalSource"]{return true;}
  if a["originalSource"]!=b["originalSource"]||a["originalText"]!=b["originalText"]||![&a["kind"],&b["kind"]].into_iter().all(|k|matches!(k.as_str(),Some("task"|"goal")))||a["kind"]==b["kind"]{return false;}
  let exact=|r:&Value|r["conditions"].as_array().into_iter().flatten().filter(|v|matches!(v["kind"].as_str(),Some("desired-goal-condition"|"original-task-condition"))).filter_map(|v|atom(&v["atom"])).map(|a|a.key()).collect::<BTreeSet<_>>();
  let x=exact(a);!x.is_empty()&&x==exact(b)&&[a,b].iter().all(|r|r["originalSourceObligationContract"]["sourceComponentContracts"].as_array().is_none_or(|v|v.len()==1))
 };
 let mut distinct:Vec<Value>=Vec::new();for row in result{if !distinct.iter().any(|old|equivalent(&old["record"],&row["record"])){distinct.push(row);}}Ok(distinct)
}
/// A foreign assumption can affect a prior objective in another language
/// only through one independently qualified role mapping to a relevant
/// predicate/arity/polarity in its actual backward dependency graph.
fn hypothetical_role_projections(s:&Interaction,query:&[Atom],original:&[Atom],cancel:&AtomicBool)->(Vec<Atom>,Vec<Value>,BTreeSet<String>){
 let key=|a:&Atom|(a.predicate.clone(),a.arguments.len());let mut required=query.iter().map(key).collect::<BTreeSet<_>>();
 let memory=if s.meaning_memory_grant==0{64<<20}else{s.meaning_memory_grant};let mut agenda=std::collections::VecDeque::from_iter(required.iter().cloned());let mut by_head=BTreeMap::<(String,usize),BTreeSet<(String,usize)>>::new();for r in &s.knowledge.rules{if !r.epistemic.conditional(){by_head.entry(key(&r.conclusion)).or_default().extend(r.premises.iter().map(key));}}while let Some(head)=agenda.pop_front(){if cancel.load(Ordering::Acquire){return(original.to_vec(),vec![],BTreeSet::new());}for premise in by_head.get(&head).into_iter().flatten(){if required.insert(premise.clone()){agenda.push_back(premise.clone());}}if (required.len()as u64).saturating_mul(512)>memory/8{return(original.to_vec(),vec![json!({"actualOriginalDependencyClosureDeferred":true,"actualNoPartialSemanticProjectionSelected":true})],BTreeSet::new());}}
 let mut actual=original.to_vec();let mut receipts=vec![];let mut roots=BTreeSet::new();
 for a in original{if cancel.load(Ordering::Acquire){break;}if required.contains(&key(a)){continue;}
  let mut candidates=BTreeMap::<String,(Atom,Value)>::new();for row in role_equivalence_learning::correction_candidates(s,a,cancel){if row["sourceDisjointValidated"]!=true{continue;}let Ok(b)=decode::<Atom>(&row["atom"],"hypothetical role-equivalent proposition")else{continue;};if b.validate(true).is_err()||b.negative!=a.negative||!required.contains(&key(&b)){continue;}candidates.entry(b.key()).or_insert((b,row));}
  if candidates.len()!=1{if !candidates.is_empty(){receipts.push(json!({"originalAssumption":a,"competingRelevantRoleProjections":candidates.into_values().map(|(_,r)|r).collect::<Vec<_>>(),"projectionNotSelected":true}));}continue;}
  let(b,row)=candidates.into_values().next().unwrap();for edge in row["mappingPath"].as_array().into_iter().flatten(){for k in ["fitSources","heldoutSources"]{roots.extend(edge[k].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}
  if !actual.contains(&b){actual.push(b.clone());}receipts.push(json!({"originalAssumption":a,"projectedAssumption":b,"actualQualifiedRoleMapping":row,"isolatedBranchOnly":true,"originalSourcePreserved":true}));
 }
 (actual,receipts,roots)
}
fn lifecycle_response(s:&mut Interaction,row:&Value,witness:&Value,state:&str,receipt:Option<Value>,requires_reactivate:bool)->bool{
 let language=witness["sourceLanguage"].as_str().unwrap_or("en");let original=row["originalText"].as_str().unwrap_or("");let text=match(language,state,requires_reactivate){
 ("fr","paused",_)=>format!("J’ai mis en pause « {original} ». Je conserve son contexte et ne le reprendrai qu’à votre demande explicite."),("de","paused",_)=>format!("„{original}“ ist pausiert. Der Kontext bleibt erhalten; ich nehme das Ziel nur auf deine ausdrückliche Aufforderung wieder auf."),("ja","paused",_)=>format!("「{original}」を一時停止しました。文脈は保持し、明示的な再開依頼があるまで続けません。"),(_,"paused",_)=>format!("I've paused “{original}”. Its context is retained; I won't continue it until you explicitly ask."),
 ("fr","cancelled",true)=>format!("« {original} » a été annulé. Une réactivation explicite est nécessaire avant de le reprendre."),("de","cancelled",true)=>format!("„{original}“ wurde abgebrochen. Es muss ausdrücklich reaktiviert werden, bevor ich es fortsetze."),("ja","cancelled",true)=>format!("「{original}」は取り消されています。続けるには明示的な再有効化が必要です。"),(_,"cancelled",true)=>format!("“{original}” was cancelled. I need an explicit request to reopen it, rather than assuming it should continue."),
 ("fr","cancelled",_)=>format!("J’ai annulé « {original} » comme objectif actif et conservé son contexte."),("de","cancelled",_)=>format!("Ich habe „{original}“ als aktives Ziel beendet und den Kontext beibehalten."),("ja","cancelled",_)=>format!("「{original}」を実行中の目標から取り消しました。以前の文脈は保持しています。"),(_,"cancelled",_)=>format!("I've cancelled “{original}” as an active objective, while retaining its context."),
 ("fr",_,_)=>format!("« {original} » est de nouveau actif. Aucune nouvelle action externe n’a été autorisée."),("de",_,_)=>format!("„{original}“ ist wieder aktiv. Dabei wurde keine neue externe Aktion autorisiert."),("ja",_,_)=>format!("「{original}」を再び有効にしました。新たな外部操作は許可されていません。"),_=>format!("“{original}” is active again. This doesn't authorize any new external action.")};
 s.meaning=json!({"act":"source-context-intent-lifecycle","actualOriginalReferencedIntent":row["identity"],"actualOriginalIntentSource":row["originalSource"],"actualOwnerIntentLifecycleTransition":receipt,"actualIntentLifecycleState":state,"actualOriginalIntentMeaningRetained":true,"actualExplicitReactivationRequired":requires_reactivate,"actualNoNewEffectAuthority":true,"externalEffectsAuthorized":false});s.answers=json!({"status":"source-context-intent-lifecycle","actualOwnerIntentLifecycleTransition":receipt,"actualIntentLifecycleState":state,"actualNoExternalEffectOrReexecution":true,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text,"basis":"exact-current-owner-intent-lifecycle"}));s.language=language.into();s.phase="done".into();s.blocker=Value::Null;s.pending=None;true
}
fn replay(s:&mut Interaction,row:&Value,witness:&Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if assessment_compare::paired(witness){return assessment_compare::answer(s,row,witness,grant,cancel);}
 if let Some(outcome)=super::pragmatic_demand::review(s,row,witness,grant,cancel)?{return Ok(outcome);}
 let Some(identity)=row["identity"].as_str()else{return Ok(false);};let language=witness["sourceLanguage"].as_str().unwrap_or("en");let op=witness["operation"].as_str().unwrap_or("");
 if matches!(op,"suspend-intent"|"cancel-intent"|"reactivate-intent"){
  if registered_utterance(&s.source)||!super::lifecycle::explicit(witness){return Ok(false);}
  let status=super::lifecycle::status(s,row["kind"].as_str().unwrap_or(""),identity,row["originalSource"].as_str().unwrap_or(""),row["originalTextSha256"].as_str());
  let transition=super::lifecycle::transition(s,row,witness,grant,cancel)?;
  if let Some(record)=transition.as_ref(){if matches!(op,"suspend-intent"|"cancel-intent"){crate::cognition::workspace::autonomous_goal_dialogue::retire_live_lifecycle_preparation(s,row)?;}let after=record["body"]["actualResultingIntentLifecycleState"].as_str().unwrap_or("active");return Ok(lifecycle_response(s,row,witness,after,Some(record.clone()),false));}
  let unchanged=match op{"suspend-intent"=>matches!(status.as_str(),"paused"|"cancelled"),"cancel-intent"=>status=="cancelled","reactivate-intent"=>status=="active",_=>false};if unchanged{return Ok(lifecycle_response(s,row,witness,&status,None,false));}return Ok(false);
 }
 if !registered_utterance(&s.source)&&op=="continue"{
  if !super::lifecycle::explicit(witness){return Ok(false);}
  let kind=row["kind"].as_str().unwrap_or("");let status=super::lifecycle::status(s,kind,identity,row["originalSource"].as_str().unwrap_or(""),row["originalTextSha256"].as_str());
  if status=="cancelled"{return Ok(lifecycle_response(s,row,witness,"cancelled",None,true));}
  let changed=if status=="paused"{super::lifecycle::transition(s,row,witness,grant,cancel)?}else{None};if status=="paused"&&changed.is_none(){return Ok(lifecycle_response(s,row,witness,"paused",None,false));}
  let resumed=if row["actualPendingPureGoalProjectionOnly"]==true{
   let old_language=s.language.clone();s.language=language.into();let resumed=crate::cognition::workspace::autonomous_goal_dialogue::resume_selected_live_pure(s,row,witness,grant,cancel)?;if !resumed{s.language=old_language;}resumed
  }else if kind=="goal"{goal_deliberation::resume_identity(s,identity,witness)?}else if kind=="question"{discourse_purpose::resume_identity(s,identity,false,language,witness)?}else{false};
  if resumed{if let Some(receipt)=changed{s.meaning["actualOwnerIntentLifecycleTransition"]=receipt.clone();if s.answers.is_object(){s.answers["actualOwnerIntentLifecycleTransition"]=receipt;}}return Ok(true);}
  if let Some(receipt)=changed{return Ok(lifecycle_response(s,row,witness,"active",Some(receipt),false));}return Ok(false);
 }
 if matches!(op,"withhold-context-operation"|"clarify-negated-context-operation"){
  let original=row["originalText"].as_str().unwrap_or("");let uncertain=op=="clarify-negated-context-operation";let text=match(language,uncertain){("fr",true)=>format!("Vous évoquez « {original} » avec une négation. Souhaitez-vous que je m’abstienne de reprendre ce sujet, ou que j’explique pourquoi il n’a pas avancé ?"),("fr",false)=>format!("Compris. Je ne reprends pas « {original} » à la suite de ce message."),("de",true)=>format!("Du beziehst dich mit einer Verneinung auf „{original}“. Soll ich das Thema nicht wieder aufnehmen, oder erklären, warum es nicht weiterging?"),("de",false)=>format!("Verstanden. Ich nehme „{original}“ aufgrund dieser Nachricht nicht wieder auf."),("ja",true)=>format!("「{original}」への言及には否定が含まれます。再開しないことを望むのか、それとも進まなかった理由を尋ねていますか？"),("ja",false)=>format!("承知しました。この発言を根拠に「{original}」を再開しません。"),(_,true)=>format!("You referred to “{original}” with a negated operation. Should I leave it alone, or explain why it has not progressed?"),(_,false)=>format!("Understood. I won't resume “{original}” on the basis of this message.")};
  s.meaning=json!({"act":"source-context-operation-withheld","actualOriginalReferencedIntent":row["identity"],"actualOriginalIntentSource":row["originalSource"],"actualOriginalMatrixNegation":witness["actualOriginalMatrixPolarityWitnesses"],"actualPositiveOperationNotAuthorized":witness["actualPositiveMatrixOperation"],"actualPragmaticForceUnresolved":uncertain,"actualNoOldGoalExecutionInitiated":true,"externalEffectsAuthorized":false});s.answers=json!({"status":if uncertain{"clarification"}else{"source-context-operation-withheld"},"actualNoExternalEffectOrReexecution":true,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text,"basis":"exact-source-negated-context-operation"}));s.language=language.into();s.phase="done".into();s.blocker=Value::Null;s.pending=None;return Ok(true);
 }
 if op=="hypothetical-reconsideration"{
  let guard=&witness["conditional"];if !registered_utterance(&s.source)||row["kind"]=="goal"||guard["assumptions"].as_array().is_none_or(|v|v.is_empty())||guard["actualOriginalGuardExpressions"].as_array().is_some_and(|v|v.len()>1){return super::super::composed_scope::resume_contextual_guarded_target(s,guard,row,witness,language,grant,cancel);}
  let Some(question)=discourse_purpose::query_identity(s,identity)else{return Ok(false);};let query=&question["query"];if query["act"]!="query"||query["exactNativeQueryScopeVerified"]!=true{return super::super::composed_scope::resume_contextual_guarded_target(s,guard,row,witness,language,grant,cancel);}
  let query_atoms=atoms(query)?;let original_assumptions=decode::<Vec<Atom>>(&witness["conditional"]["assumptions"],"original contextual assumptions")?;if original_assumptions.is_empty()||query_atoms.is_empty(){return Ok(false);}let(assumptions,projection_receipts,projection_roots)=hypothetical_role_projections(s,&query_atoms,&original_assumptions,cancel);
 let mut roots=row["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();roots.extend(projection_roots);
  s.time=decode(&question["originalTime"],"original hypothetical query time")?;
  s.meaning=json!({"act":"counterfactual-query","atoms":query_atoms,"assumptions":assumptions,"originalSourceAssumptions":original_assumptions,"qualifiedIsolatedAssumptionRoleProjections":projection_receipts,"retract":[],"replaceOpposites":true,"composition":"asterion.control.conversational-scenario/1","scenarioSource":s.source,"scenarioSourceEvidence":{"originalAssumptionEvidence":witness["conditional"],"querySourceEvidence":{"priorQuerySource":question["originalSource"],"priorQuestionText":question["originalText"],"queryIdentity":identity},"originalQueryPreserved":true},"queryExcluded":query["excludedBinding"],"selectedIntentIdentity":identity,"contextualResumeWitness":witness,"sourceRoots":roots,"factualContextUnmodified":true,"externalEffectsAuthorized":false});
  let mut coverage=discourse_purpose::hypothetical_purpose_plan(s,&assumptions,&[]);let affected=coverage["actualAffectedOriginalReadOnlyPurposes"].as_array().into_iter().flatten().filter(|r|r["queryIdentity"]!=identity).cloned().collect::<Vec<_>>();
 if !affected.is_empty(){s.meaning["conversationPurposes"]=json!(affected);}coverage.as_object_mut().map(|r|r.remove("actualAffectedOriginalReadOnlyPurposes"));s.meaning["actualHypotheticalDependencyCoverage"]=coverage;
 if query["excludedBinding"].is_null(){s.meaning.as_object_mut().map(|m|m.remove("queryExcluded"));}
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"priorQuestionReplayedUnderIsolatedAssumption":true}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language=language.into();return Ok(true);
 }
 match row["kind"].as_str(){
  Some("question")=>discourse_purpose::resume_identity(s,identity,op=="explain",language,witness),
  Some("goal")=>goal_deliberation::resume_identity(s,identity,witness),
  Some("conditional-goal")=>conditional_goal::resume_source(s,row,witness,language,grant,cancel),
  Some("task")=>finish_review(s,row,witness.clone(),language,grant,cancel),
  Some("document-question")=>super::super::super::document_question_dialogue::resume_original(s,&row["actualOrigin"]["documentFocus"],identity,witness,grant,cancel),
  _=>Ok(false)
 }
}
/// Derive cross-objective implications only from actual retained native
/// rules with a fully grounded substitution. Desired conditions are not
/// asserted; unverified prerequisites remain explicitly hypothetical.
fn cross_objective_implications(s:&Interaction,a:&[Value],b:&[Value],cancel:&AtomicBool)->Result<Vec<Value>,String>{
 if !s.knowledge.complete(){return Ok(vec![]);}let mut result=vec![];let mut seen=BTreeSet::new();let mut work=0usize;
 for (left,right,direction)in [(a,b,"first-to-second"),(b,a,"second-to-first")]{let left_atoms=left.iter().filter_map(|r|atom(&r["atom"])).filter(|a|a.validate(true).is_ok()).collect::<Vec<_>>();for target in right.iter().filter_map(|r|atom(&r["atom"])).filter(|a|a.validate(true).is_ok()){
  for rule in s.knowledge.rules.iter().filter(|r|r.conclusion.predicate==target.predicate&&r.conclusion.negative==target.negative).take(128){if cancel.load(Ordering::Acquire)||work>=512||result.len()>=8{return Ok(result);}work+=1;if rule.premises.is_empty()||rule.premises.len()>8{continue;}let mut bindings=Bindings::new();if !semantic::unify_atom(&rule.conclusion,&target,&mut bindings)?{continue;}let premises=rule.premises.iter().map(|p|semantic::substitute_atom(p,&bindings)).collect::<Result<Vec<_>,_>>()?;if premises.iter().any(|p|p.validate(true).is_err())||!premises.iter().any(|p|left_atoms.contains(p)){continue;}
   let mut conditions=vec![];for p in premises{let desired=left_atoms.contains(&p);let proof=s.knowledge.query(&p,s.time)?;conditions.push(json!({"atom":p,"conditionInSourceObjective":desired,"actualCurrentProof":proof,"hypotheticalUntilObserved":proof["status"]!="supported"}));}
   let all_current=conditions.iter().all(|r|r["actualCurrentProof"]["status"]=="supported");let conflict=conditions.iter().any(|r|matches!(r["actualCurrentProof"]["status"].as_str(),Some("refuted"|"inconsistent")));let complete=conditions.iter().all(|r|r["conditionInSourceObjective"]==true||r["actualCurrentProof"]["status"]=="supported");let key=json!([direction,rule.id,target]).to_string();if !seen.insert(key){continue;}
   result.push(json!({"direction":direction,"targetCondition":target,"actualNativeRule":rule,"groundedPremiseConditions":conditions,"sourceObjectivesAloneNotAsserted":true,"allPrerequisitesPresentInObjectiveOrCurrentProof":complete,"allPrerequisitesCurrentlyObserved":all_current,"contraryCurrentEvidence":conflict,"ruleEpistemicConditional":rule.epistemic.conditional(),"currentTargetProof":s.knowledge.query(&target,s.time)?,"causalIdentificationEstablished":false,"worldFactsAsserted":false}));
  }
 }}Ok(result)
}
fn compare(s:&mut Interaction,records:&[Value],witness:&Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if records.len()!=2{return Ok(false);}let a=&records[0];let b=&records[1];let mut same=vec![];let mut opposing=vec![];let mut distinct=vec![];
 let ac=a["conditions"].as_array().cloned().unwrap_or_default();let bc=b["conditions"].as_array().cloned().unwrap_or_default();
 for r in &ac{let Some(atom)=atom(&r["atom"])else{continue;};if let Some(other)=bc.iter().find(|v|v["atom"]==json!(atom)){same.push(json!({"firstCondition":r,"secondCondition":other}));}else if let Some(other)=bc.iter().find(|v|v["atom"]==json!(atom.opposite())){opposing.push(json!({"firstCondition":r,"secondCondition":other,"intentConflictNotFactContradiction":true}));}else{distinct.push(json!({"side":"first","condition":r}));}}
 for r in &bc{if let Some(a)=atom(&r["atom"]){if !ac.iter().any(|v|v["atom"]==json!(a)||v["atom"]==json!(a.opposite())){distinct.push(json!({"side":"second","condition":r}));}}}
 // Actual proof statuses are refreshed independently; original task/goal
 // scopes remain intact and comparison is not approval for modification.
 let mut observations=vec![];for r in ac.iter().chain(&bc).take(16){if cancel.load(Ordering::Acquire){break;}let Some(a)=atom(&r["atom"])else{continue;};if a.validate(true).is_ok()&&s.knowledge.complete(){observations.push(json!({"condition":r,"currentActualProof":s.knowledge.query(&a,s.time)?}));}}
 let implications=cross_objective_implications(s,&ac,&bc,cancel)?;let language=witness["sourceLanguage"].as_str().unwrap_or("en");let intro=match language{"fr"=>format!("Les deux objectifs ont {} conditions identiques, {} opposées et {} distinctes.",same.len(),opposing.len(),distinct.len()),"de"=>format!("Die beiden Ziele haben {} gleiche, {} entgegengesetzte und {} unterschiedliche Bedingungen.",same.len(),opposing.len(),distinct.len()),"ja"=>format!("2つの目標には、共通する条件が{}件、対立する条件が{}件、異なる条件が{}件あります。",same.len(),opposing.len(),distinct.len()),_=>format!("These two retained objectives have {} shared exact conditions, {} opposing conditions, and {} distinct conditions.",same.len(),opposing.len(),distinct.len())};
 let realize=|a:&Atom|->Result<String,String>{
  if language=="en"{if let Some(v)=realize_scoped_leaf(s,&json!(a),grant,cancel)?{return Ok(v);}}
  else if matches!(language,"fr"|"de"){if let Some(v)=foreign_roles::render_reply_atom(s,a,grant,cancel)?{if let Some(t)=v["text"].as_str(){return Ok(t.to_owned());}}}
  else if language=="ja"{if let Some(v)=japanese_roles::render_original_atom(s,a,grant,cancel)?{if let Some(t)=v["text"].as_str(){return Ok(t.to_owned());}}}
  Ok(format!("{}{}({})",if a.negative{"¬"}else{""},a.predicate,a.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", ")))
 };
 let mut detail=vec![];for r in same.iter().take(3){if let Some(a)=atom(&r["firstCondition"]["atom"]){detail.push(format!("• {}",realize(&a)?));}}
 for r in opposing.iter().take(4){let a=atom(&r["firstCondition"]["atom"]);let b=atom(&r["secondCondition"]["atom"]);if let(Some(a),Some(b))=(a,b){detail.push(format!("• {} / {}",realize(&a)?,realize(&b)?));}}
 for r in distinct.iter().take(4){if let Some(a)=atom(&r["condition"]["atom"]){detail.push(format!("• {}: {}",r["side"].as_str().unwrap_or(""),realize(&a)?));}}
 for r in implications.iter().take(3){if let Some(target)=atom(&r["targetCondition"]){let conclusion=realize(&target)?;let direction=r["direction"].as_str().unwrap_or("");let ready=r["allPrerequisitesPresentInObjectiveOrCurrentProof"]==true&&r["contraryCurrentEvidence"]==false;let line=match (language,direction,ready){("fr","first-to-second",true)=>format!("Le premier objectif pourrait contribuer au second : {conclusion}."),("fr","second-to-first",true)=>format!("Le second objectif pourrait contribuer au premier : {conclusion}."),("fr",_,false)=>format!("Un lien logique reste conditionnel : {conclusion}."),("de","first-to-second",true)=>format!("Das erste Ziel könnte zum zweiten beitragen: {conclusion}."),("de","second-to-first",true)=>format!("Das zweite Ziel könnte zum ersten beitragen: {conclusion}."),("de",_,false)=>format!("Eine logische Verbindung bleibt bedingt: {conclusion}."),("ja",_,true)=>format!("記録された条件から、もう一方の目標につながる可能性があります：{conclusion}"),("ja",_,false)=>format!("この論理的な関係には未確認の前提があります：{conclusion}"),(_,"first-to-second",true)=>format!("The first objective could contribute to the second: {conclusion}."),(_,"second-to-first",true)=>format!("The second objective could contribute to the first: {conclusion}."),(_,_,_)=>format!("A logical connection remains conditional: {conclusion}."),};detail.push(line);}}
 let text=if detail.is_empty(){intro}else{format!("{intro}\n{}",detail.join("\n"))};
 s.meaning=json!({"act":"source-context-comparison","originalSource":s.source,"selectedIntentIdentities":[a["identity"],b["identity"]],"contextualResumeWitness":witness,"readOnly":true});
 s.answers=json!({"status":"source-context-compared","actualOriginalObjectives":records,"sharedConditions":same,"opposedConditions":opposing,"distinctConditions":distinct,"actualProofReassessments":observations,"actualCrossObjectiveRuleImplications":implications,"implicationsAreNotIdentifiedCausalEffects":true,"externalEffectsAuthorized":false,"originalObjectivesModified":false});s.responses.push(json!({"text":text}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;s.language=language.into();let _=grant;Ok(true)
}
fn original_target_pin(row:&Value)->Result<String,String>{
 let conditions=row["conditions"].as_array().into_iter().flatten().map(|r|json!({"kind":r["kind"],"atom":r["atom"],"sourceRoots":r["sourceRoots"],"actualOriginalSourceSpan":r["actualOriginalSourceSpan"]})).collect::<Vec<_>>();
 digest("control.source-context-selected-prior-scope",&json!([row["identity"],row["kind"],row["originalSource"],row["originalTextSha256"],row["originalSourceObligationContract"],conditions]))
}
fn joint_target_record(row:&Value)->Result<Value,String>{
 let target=&row["record"];Ok(json!({"identity":target["identity"],"kind":target["kind"],"originalSource":target["originalSource"],"originalText":target["originalText"],"originalTextSha256":target["originalTextSha256"],"sourceRoots":target["sourceRoots"],"actualOriginalTargetScopePin":original_target_pin(target)?,"actualOriginalTargetSelectionWitness":{"exactSourceEntityReferences":row["exactSourceEntityReferences"],"exactPriorOriginalText":row["exactPriorOriginalText"],"exactDocumentQuestionTopicReferences":row["exactDocumentQuestionTopicReferences"],"currentSelectedTopic":row["currentSelectedTopic"],"sourceLexicalTopicProposals":row["sourceLexicalTopicProposals"],"actualNativePropositionalReferenceAlignment":row["actualNativePropositionalReferenceAlignment"]}}))
}
fn joint_choice_label(language:&str,choice:&Value)->String{
 let op=if choice["actualOtherOriginalOperationClarification"]==true{match language{"fr"=>"Autre sens — préciser","de"=>"Andere Bedeutung — bitte angeben","ja"=>"別の意味を説明する",_=>"Another meaning — clarify"}}else{operation_acquisition::operation_label(language,choice["witness"]["operation"].as_str().unwrap_or(""))};
 if choice["actualOtherOriginalOperationClarification"]==true{return op.to_owned();}
 let targets=choice["targets"].as_array().into_iter().flatten().filter_map(|row|row["originalText"].as_str()).collect::<Vec<_>>();
 if targets.is_empty(){let unresolved=match language{"fr"=>"sujet à préciser","de"=>"Thema noch zu bestimmen","ja"=>"対象は未確定",_=>"earlier scope not yet identified"};return format!("{op}: {unresolved}");}
 format!("{op}: {}",targets.join(if language=="ja"{"、"}else{" / "}))
}
fn offer_joint(s:&mut Interaction,choices:Vec<Value>,language:&str)->Result<bool,String>{
 let labels=choices.iter().map(|choice|joint_choice_label(language,choice)).collect::<Vec<_>>();
 let mut pending=json!({"schema":RESUME_SCHEMA,"source":s.source,"originalUtterance":s.text,"actualOriginalUtteranceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalProjectIdentity":super::super::super::meaning_context::project_identity(s),"actualJointOperationTargetSelection":true,"actualOriginalOperationAndTargetChoices":choices,"actualExactDisplayedChoiceLabels":labels});pending["digest"]=json!(pin(&pending)?);
 s.discourse[PENDING]=pending;
 let introduction=match language{"fr"=>"Quelle opération et quel sujet précédent voulez-vous ?", "de"=>"Welche Operation und welches frühere Thema meinst du?", "ja"=>"どの操作と以前の対象を意図していますか？",_=>"Which operation and earlier question or objective did you mean?"};
 let text=format!("{introduction}\n{}",labels.iter().enumerate().map(|(i,label)|format!("{}. {label}",i+1)).collect::<Vec<_>>().join("\n"));
 s.meaning=json!({"act":"source-conversation-clarification","originalSource":s.source,"actualJointContextOperationTargetAmbiguity":true,"actualOriginalOperationAndTargetChoices":choices,"actualNoPriorActionOrMeaningSelected":true,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-context-operation-and-target-ambiguous","actualOriginalOperationAndTargetChoices":choices,"originalIntentPreserved":true,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":text,"basis":"exact-original-context-operation-and-target-ambiguity"}));s.language=language.into();reject(s,"source-context-operation-and-target-selection",json!({"actualOriginalScopeAlternativesRetained":true,"externalEffectsAuthorized":false}));Ok(true)
}
fn choose_joint(s:&mut Interaction,pending:&Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let Some(source)=pending["source"].as_str().filter(|v|registered_utterance(v))else{return Ok(false);};let Some(original)=pending["originalUtterance"].as_str()else{return Ok(false);};
 if pending["actualOriginalUtteranceSha256"]!=asterion_store::persistence::hash(original.as_bytes())||pending["actualOriginalProjectIdentity"]!=json!(super::super::super::meaning_context::project_identity(s)){return Ok(false);}
 let turns=super::super::conversation_graph::entries(s);
 if !turns.iter().any(|r|r["originalSource"]==source&&r["originalText"]==original&&r["actualOriginalTextSha256"]==pending["actualOriginalUtteranceSha256"]){return Ok(false);}
 let raw=s.text.trim();let recent=turns.first().is_some_and(|r|r["originalSource"]==source);if !recent&&!raw.starts_with("option "){return Ok(false);}
 let Some(choices)=pending["actualOriginalOperationAndTargetChoices"].as_array()else{return Ok(false);};let Some(labels)=pending["actualExactDisplayedChoiceLabels"].as_array().filter(|v|v.len()==choices.len())else{return Ok(false);};
 let exact=labels.iter().enumerate().filter(|(_,r)|r.as_str().is_some_and(|label|normalize(label)==normalize(raw))).map(|(i,_)|i).collect::<Vec<_>>();
 let selected=raw.strip_prefix("option ").unwrap_or(raw).parse::<usize>().ok().and_then(|n|n.checked_sub(1)).or_else(||if let [i]=exact.as_slice(){Some(*i)}else{None});
 let Some(choice)=selected.and_then(|i|choices.get(i))else{return Ok(false);};let mut w=choice["witness"].clone();let Some(op)=w["operation"].as_str().map(str::to_owned)else{return Ok(false);};
 let other=choice["actualOtherOriginalOperationClarification"]==true&&op=="source-context-operation-other"&&w["actualOriginalUnknownMatrixOperation"].is_object();
 if w["actualMatrixTokenScopeComplete"]!=true||w["actualMatrixNegated"]==true||!w["conditional"].is_null()||w["originalStructure"]["originalSha256"]!=pending["actualOriginalUtteranceSha256"]||!other&&!w["actualCompetingMatrixOperationAlternatives"].as_array().is_some_and(|v|v.iter().any(|r|r==&json!(op))){return Ok(false);}
 if other{
  w["originalContinuationSource"]=json!(source);w["originalContinuationText"]=json!(original);w["actualOriginalContinuationSourceSha256"]=pending["actualOriginalUtteranceSha256"].clone();w["ownerSelectionSource"]=json!(s.source);w["actualOwnerSelectionSourceTextSha256"]=json!(asterion_store::persistence::hash(s.text.as_bytes()));w["sourceIntentRevalidated"]=json!(true);w["actualOwnerRejectedProposedUnknownContextOperations"]=json!(true);
  let language=w["sourceLanguage"].as_str().unwrap_or("en").to_owned();let raw=w["actualOriginalUnknownMatrixOperation"]["actualOriginalUnknownOperatorSurface"].as_str().unwrap_or("");
  let text=match language.as_str(){"fr"=>format!("Que signifie « {raw} » dans votre demande ?"), "de"=>format!("Was bedeutet „{raw}“ in deiner Anfrage?"),"ja"=>format!("この依頼で「{raw}」はどのような意味ですか？"),_=>format!("What did “{raw}” mean in your request?")};
  s.meaning=json!({"act":"source-conversation-clarification","contextualResumeWitness":w,"actualOwnerRejectedProposedUnknownContextOperations":true,"actualOriginalOperationStillUnresolved":true,"externalEffectsAuthorized":false});s.answers=json!({"status":"clarification","actualNoPriorActionOrMeaningSelected":true,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text,"basis":"source-confirmed-other-context-operation-meaning"}));s.language=language;s.phase="done".into();s.pending=None;s.blocker=Value::Null;s.discourse.as_object_mut().map(|r|r.remove(PENDING));return Ok(true);
 }
 let mut selected_targets=vec![];let current=rows(s);
 for chosen in choice["targets"].as_array().into_iter().flatten(){
  let Some(target)=current.iter().find(|r|r["identity"]==chosen["identity"]&&r["originalSource"]==chosen["originalSource"]&&r["originalTextSha256"]==chosen["originalTextSha256"]&&original_target_pin(r).ok().as_deref()==chosen["actualOriginalTargetScopePin"].as_str())else{return Ok(false);};selected_targets.push(target.clone());
 }
 w["originalContinuationSource"]=json!(source);w["originalContinuationText"]=json!(original);w["actualOriginalContinuationSourceSha256"]=pending["actualOriginalUtteranceSha256"].clone();w["ownerSelectionSource"]=json!(s.source);w["actualOwnerSelectionSourceTextSha256"]=json!(asterion_store::persistence::hash(s.text.as_bytes()));w["sourceIntentRevalidated"]=json!(true);w["actualOwnerExplicitlySelectedContextOperation"]=json!(true);w["actualOwnerExplicitlySelectedRetainedIntentScope"]=json!(!selected_targets.is_empty());
 w["actualSelectedContextOperationTarget"]=if selected_targets.len()==1{choice["targets"][0].clone()}else{Value::Null};
 w["actualSelectedContextOperationTargets"]=choice["targets"].clone();
 if selected_targets.is_empty(){
  if choice["actualOriginalPropositionalReferencePending"]==true&&w["actualPropositionalReferenceContent"].is_object(){
   // The current selection settles only the matrix operation. Resolve
   // the already retained original embedded content through the common
   // independent source alignment cursor. There is still no action
   // target or authority until that exact prior scope is established.
   s.discourse.as_object_mut().map(|r|r.remove(PENDING));w["actualOwnerOperationSelectionSource"]=json!(s.source);w["actualOwnerOperationSelectionTextSha256"]=json!(asterion_store::persistence::hash(s.text.as_bytes()));
   if resolve_propositional(s,w.clone(),grant,cancel)?{return Ok(true);}
  }
  // Only the operation was selected. No missing prior objective is
  // manufactured, and no earlier work is executed.
  let language=w["sourceLanguage"].as_str().unwrap_or("en").to_owned();let label=operation_acquisition::operation_label(&language,&op);
  let text=match language.as_str(){"fr"=>format!("Vous souhaitez {label}. De quel sujet précédent s’agit-il ?"),"de"=>format!("Du möchtest {label}. Welches frühere Thema meinst du?"),"ja"=>format!("{label}という操作ですね。以前のどの対象ですか？"),_=>format!("You want to {label}. Which earlier question or objective did you mean?")};
  s.meaning=json!({"act":"source-conversation-clarification","actualOwnerSelectedContextOperation":op,"contextualResumeWitness":w,"actualPriorScopeStillUnresolved":true,"externalEffectsAuthorized":false});s.answers=json!({"status":"clarification","actualOwnerSelectedContextOperation":op,"actualNoPriorScopeSelected":true,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text,"basis":"source-confirmed-operation-with-unresolved-prior-scope"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;s.language=language;s.discourse.as_object_mut().map(|r|r.remove(PENDING));return Ok(true);
 }
 s.discourse.as_object_mut().map(|r|r.remove(PENDING));
 let result=if op=="compare"&&selected_targets.len()==2{compare(s,&selected_targets,&w,grant,cancel)?}else if selected_targets.len()==1{replay(s,&selected_targets[0],&w,grant,cancel)?}else{false};
 if result&&s.meaning.is_object(){s.meaning["contextualResumeWitness"]=w;}Ok(result)
}
fn resolve_joint(s:&mut Interaction,readings:Vec<Value>,english:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,grant:&Value,work:u64,cancel:&AtomicBool)->Result<bool,String>{
 let language=readings.first().and_then(|w|w["sourceLanguage"].as_str()).unwrap_or("en").to_owned();
 // Independent source structures can disagree about the operator too.
 // Keep each exact admitted graph as its own choice. Learned read-only
 // disambiguation is permitted only for lexical alternatives under the
 // same exact matrix graph, never to silently discard a distinct graph.
 let same_lexical_topology=readings.first().is_some_and(|first|first["actualCompetingMatrixOperationAlternatives"].as_array().is_some_and(|v|v.len()>1)&&readings.iter().all(|other|other["actualCompetingMatrixOperationAlternatives"]==first["actualCompetingMatrixOperationAlternatives"]&&other["originalStructure"]["tokens"]==first["originalStructure"]["tokens"]));
 let context=json!({"actualCompetingOriginalContextOperationReadings":readings});let mut lexical_memo=open_candidate_frontier(s,&context)?;let mut remaining=work;
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut joint=vec![];let mut bytes=0u64;let mut unresolved=false;
 for w in readings{
  // Embedded propositional references retain their full native
  // content frames. The owner selects the matrix operation first; the
  // existing renewable proposition aligner then resolves the exact
  // original target rather than asking the owner to restate it.
  if w["actualPropositionalReferenceContent"].is_object(){
   unresolved=true;let choice=json!({"witness":w,"targets":[],"actualPriorTargetScopeStillUnresolved":true,"actualOriginalPropositionalReferencePending":true});
   let extent=crate::cognition::workspace::serialized_extent(&choice)?.saturating_mul(4);if bytes.saturating_add(extent)>memory/8{save_candidate_frontier(s,&context,&lexical_memo)?;s.total_work=s.total_work.saturating_add(work.saturating_sub(remaining));s.blocker=json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"actualOriginalJointOperationAndTargetFrontierRetained":true});return Ok(true);}bytes=bytes.saturating_add(extent);joint.push(choice);continue;
  }
  let result=candidates(s,&w,english,dictionary,&mut lexical_memo,&mut remaining,memory,cancel);
  let targets=match result{Ok(rows)=>rows,Err(e)if e.starts_with("E_RESOURCE")=>{save_candidate_frontier(s,&context,&lexical_memo)?;s.total_work=s.total_work.saturating_add(work.saturating_sub(remaining));s.blocker=json!({"kind":"renewable-work-grant","minimumWork":work.saturating_mul(2),"actualOriginalJointOperationAndTargetFrontierRetained":true,"detail":e});return Ok(true);},Err(e)=>return Err(e)};
  let op=w["operation"].as_str().unwrap_or("");
  let targets=if w["actualOriginalUnknownMatrixOperation"].is_object(){targets.into_iter().filter(|r|matches!(r["record"]["kind"].as_str(),Some("question"|"document-question"))&&r["sourceLexicalTopicProposals"].as_array().is_none_or(Vec::is_empty)).collect::<Vec<_>>()}else{targets};
  let groups=if op=="compare"&&!assessment_compare::paired(&w){if targets.len()==2&&targets.iter().all(|r|r["sourceLexicalTopicProposals"].as_array().is_none_or(Vec::is_empty)){vec![targets]}else{vec![]}}else{targets.into_iter().map(|r|vec![r]).collect::<Vec<_>>()};
  if groups.is_empty(){unresolved=true;let choice=json!({"witness":w,"targets":[],"actualPriorTargetScopeStillUnresolved":true});let extent=crate::cognition::workspace::serialized_extent(&choice)?.saturating_mul(4);if bytes.saturating_add(extent)>memory/8{save_candidate_frontier(s,&context,&lexical_memo)?;s.total_work=s.total_work.saturating_add(work.saturating_sub(remaining));s.blocker=json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"actualOriginalJointOperationAndTargetFrontierRetained":true});return Ok(true);}bytes=bytes.saturating_add(extent);joint.push(choice);continue;}
  for group in groups{let records=group.iter().map(joint_target_record).collect::<Result<Vec<_>,_>>()?;let choice=json!({"witness":w,"targets":records,"actualPriorTargetScopeStillUnresolved":false});let extent=crate::cognition::workspace::serialized_extent(&choice)?.saturating_mul(4);if bytes.saturating_add(extent)>memory/8{save_candidate_frontier(s,&context,&lexical_memo)?;s.total_work=s.total_work.saturating_add(work.saturating_sub(remaining));s.blocker=json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"actualOriginalJointOperationAndTargetFrontierRetained":true});return Ok(true);}bytes=bytes.saturating_add(extent);joint.push(choice);}
 }
 s.answers.as_object_mut().map(|r|r.remove("actualContextualNominalCandidateFrontier"));
 if !joint.is_empty()&&joint.iter().all(|r|r["witness"]["actualOriginalUnknownMatrixOperation"].is_object()&&r["targets"].as_array().is_none_or(Vec::is_empty)){
  s.total_work=s.total_work.saturating_add(work.saturating_sub(remaining));return Ok(false);
 }
 // Reopen actual prior owner-selected operation examples once. Acquired
 // source meaning can improve a unique read-only interpretation, never
 // activate an ambiguous, effectful, or lexically proposed target scope.
 let turns=super::super::conversation_graph::entries(s);let index=operation_acquisition::acquire(s,&turns,&mut remaining,cancel);let mut complete=true;let mut qualified=vec![];
 for(i,choice)in joint.iter_mut().enumerate(){
  let Some([target])=choice["targets"].as_array().map(Vec::as_slice)else{continue;};
  let evidence=operation_acquisition::candidate(s,&choice["witness"],target,&index,&mut remaining,cancel)?;complete&=evidence.complete;
  if let Some(receipt)=evidence.receipt{if receipt["actualLearnedOperationSelectionQualified"]==true{qualified.push(i);}choice["actualLearnedContextualOperationEvidence"]=receipt;}
 }
 s.total_work=s.total_work.saturating_add(work.saturating_sub(remaining));if joint.is_empty(){return Ok(false);}
 if same_lexical_topology&&complete&&!unresolved&&qualified.len()==1{
  let choice=&joint[qualified[0]];let op=choice["witness"]["operation"].as_str().unwrap_or("");let target=&choice["targets"][0];
  let unique=joint.iter().filter(|r|r["witness"]["operation"]==op).count()==1;
  let read_only=matches!(op,"explain"|"reconsider")&&matches!(target["kind"].as_str(),Some("question"|"document-question"))&&target["actualOriginalTargetSelectionWitness"]["sourceLexicalTopicProposals"].as_array().is_none_or(Vec::is_empty);
  if unique&&read_only{
   if let Some(record)=rows(s).into_iter().find(|r|r["identity"]==target["identity"]&&r["originalSource"]==target["originalSource"]&&original_target_pin(r).ok().as_deref()==target["actualOriginalTargetScopePin"].as_str()){
    let mut w=choice["witness"].clone();w["actualLearnedContextualOperationEvidence"]=choice["actualLearnedContextualOperationEvidence"].clone();w["actualSourceDisjointReadOnlyOperationSelection"]=json!(true);w["actualOwnerExplicitlySelectedContextOperation"]=json!(false);return replay(s,&record,&w,grant,cancel);
   }
  }
 }
 if joint.iter().any(|r|r["witness"]["actualOriginalUnknownMatrixOperation"].is_object()){
  if let Some(first)=joint.iter().find(|r|r["witness"]["actualOriginalUnknownMatrixOperation"].is_object()){let mut other=first["witness"].clone();other["actualOwnerMaySpecifyDifferentContextOperation"]=json!(true);other["operation"]=json!("source-context-operation-other");joint.push(json!({"witness":other,"targets":[],"actualOtherOriginalOperationClarification":true,"actualPriorTargetScopeStillUnresolved":true}));}
 }
 offer_joint(s,joint,&language)
}
fn offer(s:&mut Interaction,witness:Value,choices:Vec<Value>)->Result<bool,String>{
 let language=witness["sourceLanguage"].as_str().unwrap_or("en").to_owned();let recs=choices.iter().map(|r|json!({"identity":r["record"]["identity"],"kind":r["record"]["kind"],"originalSource":r["record"]["originalSource"],"originalText":r["record"]["originalText"],"sourceRoots":r["record"]["sourceRoots"],"originalTextSha256":r["record"]["originalTextSha256"],"actualOriginalIntentContractDigest":digest("control.source-resume-original-intent-contract",&r["record"]["originalSourceObligationContract"]).ok(),"selectionWitness":{"actualNativePropositionalReferenceAlignment":r["actualNativePropositionalReferenceAlignment"],"exactSourceEntityReferences":r["exactSourceEntityReferences"],"currentSelectedTopic":r["currentSelectedTopic"],"sourceLexicalTopicProposals":r["sourceLexicalTopicProposals"]}})).collect::<Vec<_>>();
 let mut pending=json!({"schema":RESUME_SCHEMA,"source":s.source,"originalUtterance":s.text,"sourceWitness":witness,"choices":recs});pending["digest"]=json!(pin(&pending)?);s.discourse[PENDING]=pending;
 let introduction=match language.as_str(){"fr"=>"À quel sujet précédent faites-vous référence ?","de"=>"Auf welches frühere Thema beziehen Sie sich?","ja"=>"どの以前の話題を指していますか？",_=>"Which earlier question or objective are you referring to?"};
 let text=format!("{introduction}\n{}",recs.iter().enumerate().map(|(i,r)|format!("{}. {}",i+1,r["originalText"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("\n"));
 s.meaning=json!({"act":"source-conversation-clarification","originalSource":s.source,"sourceContextContinuation":true});s.answers=json!({"status":"source-context-continuation-ambiguous","choices":recs,"originalIntentPreserved":true,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text}));s.language=language;reject(s,"source-context-continuation-selection",json!({"choices":recs}));Ok(true)
}
pub(super) fn choose(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let pending=s.discourse[PENDING].clone();if pending["schema"]!=RESUME_SCHEMA||pending["digest"].as_str()!=pin(&pending).ok().as_deref(){return Ok(false);}
 if pending["actualJointOperationTargetSelection"]==true{return choose_joint(s,&pending,grant,cancel);}
 let Some(source)=pending["source"].as_str().filter(|v|registered_utterance(v))else{return Ok(false);};let Some(choices)=pending["choices"].as_array()else{return Ok(false);};
 let raw=s.text.trim();let recent=s.discourse["sourceConversationIntentGraph"].as_array().and_then(|v|v.first()).is_some_and(|r|r["originalSource"]==source);if !recent&&!raw.starts_with("option "){return Ok(false);}
 let number=raw.strip_prefix("option ").unwrap_or(raw).parse::<usize>().ok().and_then(|n|n.checked_sub(1)).or_else(||(choices.len()==1&&matches!(raw.to_ascii_lowercase().as_str(),"yes"|"oui"|"ja"|"はい")).then_some(0));let exact=choices.iter().filter(|r|r["originalText"].as_str().is_some_and(|v|normalize(v)==normalize(raw))).collect::<Vec<_>>();
 let Some(chosen)=number.and_then(|i|choices.get(i)).or_else(||if let [r]=exact.as_slice(){Some(*r)}else{None})else{return Ok(false);};
 let Some(record)=rows(s).into_iter().find(|r|r["identity"]==chosen["identity"]&&r["originalSource"]==chosen["originalSource"])else{return Ok(false);};let mut witness=pending["sourceWitness"].clone();
 if chosen["originalTextSha256"]!=record["originalTextSha256"]||chosen["actualOriginalIntentContractDigest"].as_str()!=digest("control.source-resume-original-intent-contract",&record["originalSourceObligationContract"]).ok().as_deref(){return Ok(false);}
 if chosen["selectionWitness"]["actualNativePropositionalReferenceAlignment"].is_object(){witness["actualNativePropositionalReferenceAlignment"]=chosen["selectionWitness"]["actualNativePropositionalReferenceAlignment"].clone();witness["actualOwnerExplicitlySelectedRetainedIntentScope"]=json!(true);}
 // Earlier explicit operation selection may already have pinned the
 // full original continuation before a second target clarification.
 // Preserve that original content rather than replacing it by the
 // numeric option utterance that selected the matrix operation.
 if witness["originalContinuationSource"].is_string()&&witness["originalContinuationText"].as_str().is_some_and(|text|witness["actualOriginalContinuationSourceSha256"]==asterion_store::persistence::hash(text.as_bytes())){
  witness["actualLaterOwnerTargetSelectionSource"]=json!(s.source);witness["actualLaterOwnerTargetSelectionTextSha256"]=json!(asterion_store::persistence::hash(s.text.as_bytes()));witness["actualOwnerExplicitlySelectedRetainedIntentScope"]=json!(true);
  if witness["actualOwnerExplicitlySelectedContextOperation"]==true&&witness["actualOwnerOperationSelectionSource"].is_string(){
   witness["actualOwnerSelectionSourceTextSha256"]=json!(asterion_store::persistence::hash(s.text.as_bytes()));
   witness["actualSelectedContextOperationTarget"]=json!({"identity":record["identity"],"kind":record["kind"],"originalSource":record["originalSource"],"originalTextSha256":record["originalTextSha256"],"actualOriginalTargetScopePin":original_target_pin(&record)?});
  }
 }else{witness["originalContinuationSource"]=json!(source);witness["originalContinuationText"]=pending["originalUtterance"].clone();}
 witness["ownerSelectionSource"]=json!(s.source);witness["sourceIntentRevalidated"]=json!(true);
 s.discourse.as_object_mut().map(|o|o.remove(PENDING));let result=replay(s,&record,&witness,grant,cancel)?;if result&&s.meaning.is_object(){s.meaning["contextualResumeWitness"]=witness;}Ok(result)
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{begin_mode(s,grant,cancel,false)}
/// Prefer exact prior-document continuation before unrelated document
/// retrieval only for actual contextual grammar or original temporal
/// lexical evidence. Ordinary new source questions keep their direct path.
pub(super) fn begin_document_reference(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if s.text.len()>512||!s.text.trim_end().ends_with(['?','？'])||!rows(s).iter().any(|r|r["kind"]=="document-question"){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let language=if s.language=="auto"{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())}else{s.language.clone()};
 let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(&language,memory)?};let model=if let Some(pack)=pack{&pack.model}else if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}}else{return Ok(false);};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let mut contextual=graph["tokens"].as_array().into_iter().flatten().any(|n|n["tag"].as_str().is_some_and(|t|t.contains("PronType=Dem")||t.contains("PronType=Prs")&&t.contains("Person=3")));
 if !contextual&&memory/4>=control_language_structure::lexical_knowledge::minimum_verification_memory()?{let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut dictionary=control_language_structure::interlingual_bank::Bank::new(memory/2);
  let mut cache=ContextConceptCache::default();for n in graph["tokens"].as_array().into_iter().flatten().filter(|n|matches!(pos(n),"ADJ"|"ADV")).take(4){let roles=concepts(&language,model,n,&mut cache,&mut english,&mut dictionary,memory,cancel)?;if ["prior-reference","previous-reference","latest-reference","current-reference"].iter().any(|k|roles.contains_key(*k)){contextual=true;break;}}
 }
 if !contextual{return Ok(false);}begin_mode(s,grant,cancel,true)
}
fn clarify_live(s:&mut Interaction,witness:Value,choices:Vec<Value>,language:String)->Result<bool,String>{
  // Ambiguous volatile references are clarified using actual selected
  // source text. They are not written into the durable selection index,
  // and a later explicit contextual request must establish its own scope.
  let labels=choices.iter().filter_map(|r|r["record"]["originalText"].as_str()).collect::<Vec<_>>();let response=match language.as_str(){"fr"=>"À quel sujet précédent veux-tu appliquer ces hypothèses ?","de"=>"Auf welches frühere Thema möchtest du diese Annahmen anwenden?","ja"=>"この仮定を以前のどの話題に適用しますか？",_=>"Which earlier question or goal should I apply those assumptions to?"};let text=format!("{}\n{}",response,labels.join("\n"));s.meaning=json!({"act":"source-conversation-clarification","actualLiveContextualTargetOptions":choices,"actualOriginalContextOperation":witness,"actualNoDurableSelectionCreated":true,"externalEffectsAuthorized":false});s.answers=json!({"status":"clarification","actualLiveContextualTargetsUnresolved":true,"actualNoPriorActionOrMeaningSelected":true,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text,"basis":"exact-live-owner-contextual-target-ambiguity"}));s.language=language;s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
 }
fn resolve_propositional(s:&mut Interaction,witness:Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let result=super::proposition_alignment::resolve(s,&witness,grant,cancel)?;
 match result{
  super::proposition_alignment::Progress::Pending(state,used)=>{experience(s,"language.source-intent-propositional-alignment",used,None,Value::Null);s.blocker=state["blocker"].clone();super::proposition_alignment::retain(s,state);Ok(true)},
  super::proposition_alignment::Progress::Complete(choices,used)=>{
   experience(s,"language.source-intent-propositional-alignment",used,None,Value::Null);super::proposition_alignment::clear(s);s.blocker=Value::Null;
   if choices.is_empty(){return Ok(false);}
   if choices.len()==1&&choices[0]["actualNativePropositionalReferenceAlignment"]["actualSourceContextQualifiedReference"]==true{
    let mut admitted=witness;admitted["actualNativePropositionalReferenceAlignment"]=choices[0]["actualNativePropositionalReferenceAlignment"].clone();admitted["actualUniqueCompleteOriginalPropositionalIntentReference"]=json!(true);return replay(s,&choices[0]["record"],&admitted,grant,cancel);
   }
   if !registered_utterance(&s.source){let language=witness["sourceLanguage"].as_str().unwrap_or("en").to_owned();return clarify_live(s,witness,choices,language);}
   offer(s,witness,choices)
  }
 }
}
fn begin_mode(s:&mut Interaction,grant:&Value,cancel:&AtomicBool,document_only:bool)->Result<bool,String>{
 let live=!registered_utterance(&s.source);
 if !s.meaning.is_null()||live&&(document_only||!super::super::turn_synthesis::live_expression_source(s,&s.source)){return Ok(false);}
 if !document_only{if let Some(witness)=super::proposition_alignment::pending_witness(s){return resolve_propositional(s,witness,grant,cancel);}else{super::proposition_alignment::clear(s);}}
 let interrupted_delivery=if document_only{Value::Null}else{crate::cognition::workspace::source_speech_expression::interrupted_native_delivery_context(s)};
 // A volatile turn can resume an exact interrupted read-only delivery or
 // an independently selected same-lease pure original native computation.
 // No ordinary stored action or project mutation is activated here.
 let attached_visual=!document_only&&live&&crate::cognition::workspace::source_elysium_av_context::can_continue_attached_visual(s);
 if interrupted_delivery.is_null()&&contextual_rows(s).is_empty()&&!attached_visual{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if (s.text.len()as u64).saturating_mul(64)>memory/4||memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let language=if matches!(s.language.as_str(),"fr"|"de"|"ja"){s.language.clone()}else if s.language=="auto"{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())}else{"en".into()};
 let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(&language,memory)?};let model=if let Some(pack)=pack{&pack.model}else{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut dictionary=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let mut cache=ContextConceptCache::default();let work=grant["work"].as_u64().unwrap_or(0);if work<64{return Ok(false);}let width=((work.ilog2()as usize)/2).max(1);let mut parser_work=usize::try_from(work/2).unwrap_or(usize::MAX);let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,width,width,memory/4,cancel)?;
 let key=|v:&Value|json!([v["operation"],v["conditional"]["actualGuardSemanticKeys"],v["actualMatrixNegated"],v["temporalReferenceScope"],super::pragmatic_demand::reading_key(v),super::proposition_alignment::reading_key(&v["actualPropositionalReferenceContent"]),v["sourceNominalSpans"].as_array().into_iter().flatten().filter(|r|r["genericContextReference"]!=true).map(|r|&r["sourceSpan"]).collect::<Vec<_>>()]).to_string();let mut readings=BTreeMap::new();let initial=parser_work;
 for candidate in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])){if cancel.load(Ordering::Acquire){return Ok(false);}let result=source_reading(s,&language,model,candidate,&interrupted_delivery,&mut cache,&mut english,&mut dictionary,memory,parser_work,cancel).and_then(|r|if document_only{Ok(r)}else{super::pragmatic_demand::refine(s,model,candidate,r,grant,cancel)});match result{Ok(Some(r))=>{parser_work=parser_work.saturating_sub(r["conditional"]["actualGuardWorkConsumed"].as_u64().unwrap_or(0)as usize);
  if r["operation"]=="source-context-operation-ambiguous"{
   for operation in r["actualCompetingMatrixOperationAlternatives"].as_array().into_iter().flatten().filter_map(Value::as_str){let mut alternative=r.clone();alternative["operation"]=json!(operation);alternative["actualPositiveMatrixOperation"]=json!(operation);alternative["actualOriginalMatrixOperationAlternative"]=json!(true);readings.entry(key(&alternative)).or_insert(alternative);}
  }else{readings.entry(key(&r)).or_insert(r);}
 },Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{s.blocker=json!({"kind":"renewable-work-grant","actualOriginalContextOperationScopeRetained":true,"actualCompleteContextualScopeComparisonDeferred":true,"detail":e,"minimumWork":work.saturating_mul(2)});return Ok(true);},Err(e)=>return Err(e)}}
 s.total_work=s.total_work.saturating_add(initial.saturating_sub(parser_work)as u64);
 if readings.len()>1{if let Some(merged)=super::pragmatic_demand::merge(s,&readings.values().cloned().collect::<Vec<_>>())?{readings.clear();readings.insert(key(&merged),merged);}}
 if readings.len()!=1{
  let joint=readings.values().filter_map(|r|r["operation"].as_str()).collect::<BTreeSet<_>>().len()>1&&readings.values().all(|r|r["actualMatrixTokenScopeComplete"]==true&&r["actualMatrixNegated"]!=true&&r["conditional"].is_null()&&r["actualImplicitFragmentOperationUnchosen"]!=true);
  if joint&&!document_only&&!live{return resolve_joint(s,readings.into_values().collect(),&mut english,&mut dictionary,grant,work.saturating_sub(initial.saturating_sub(parser_work)as u64),cancel);}
  if joint&&live{let alternatives=readings.into_values().collect::<Vec<_>>();s.meaning=json!({"act":"source-conversation-clarification","actualCompetingOriginalContextOperations":alternatives,"actualNoDurableSelectionCreated":true,"externalEffectsAuthorized":false});s.answers=json!({"status":"clarification","actualNoPriorActionOrMeaningSelected":true,"externalEffectsAuthorized":false});let labels=alternatives.iter().filter_map(|r|r["operation"].as_str()).map(|op|operation_acquisition::operation_label(&language,op)).collect::<Vec<_>>();let lead=match language.as_str(){"fr"=>"Quelle opération voulez-vous effectuer sur le sujet précédent ?", "de"=>"Welche Operation meinst du für das frühere Thema?", "ja"=>"以前の対象についてどの操作を意図していますか？",_=>"Which operation did you mean for the earlier topic?"};s.responses.push(json!({"text":format!("{lead} {}",labels.join(" / ")),"basis":"exact-live-context-operation-ambiguity"}));s.language=language;s.phase="done".into();s.pending=None;s.blocker=Value::Null;return Ok(true);}
  if readings.len()>1&&readings.values().all(|r|r["conditional"].is_object()||r["actualMatrixNegated"]==true){let alternatives=readings.into_values().collect::<Vec<_>>();s.meaning=json!({"act":"source-conversation-clarification","actualCompetingOriginalContextualReadings":alternatives,"actualNoPriorActionOrMeaningSelected":true,"externalEffectsAuthorized":false});s.answers=json!({"status":"source-context-pragmatic-scope-ambiguous","actualCompetingOriginalContextualReadings":alternatives,"worldFactsAsserted":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":match language.as_str(){"fr"=>"Le lien entre les conditions et le sujet précédent admet plusieurs lectures. Peux-tu préciser la portée voulue ?","de"=>"Die Bedingungen und der Bezug zum früheren Thema lassen mehrere Lesarten zu. Welche meinst du?","ja"=>"条件と以前の話題の結び付きには複数の解釈があります。どの意味を意図していますか？",_=>"There is more than one possible scope for the conditions and the earlier topic. Which meaning did you intend?"}}));s.language=language;reject(s,"source-context-pragmatic-scope-ambiguous",json!({"actualOriginalScopeAlternativesRetained":true,"externalEffectsAuthorized":false}));return Ok(true);}return Ok(false);}let witness=readings.into_values().next().unwrap();if attached_visual{let mut remaining=grant.clone();remaining["work"]=json!(work.saturating_sub(initial.saturating_sub(parser_work)as u64));if crate::cognition::workspace::source_elysium_av_context::resume_attached_visual(s,&witness,&remaining,cancel)?{return Ok(true);}}if witness["actualPropositionalReferenceContent"].is_object(){if document_only||live&&witness["operation"]!="hypothetical-reconsideration"{return Ok(false);}return resolve_propositional(s,witness,grant,cancel);}if !document_only&&crate::cognition::workspace::source_speech_expression::resume_interrupted_native_delivery(s,&witness,grant,cancel)?{return Ok(true);}if live&&witness["operation"]!="hypothetical-reconsideration"&&!super::lifecycle::explicit(&witness)&&!super::pragmatic_demand::verified(s,&witness)&&!assessment_compare::paired(&witness)&&!assessment_compare::current_status_fragment(&witness)&&witness["operation"]!="withhold-context-operation"{return Ok(false);}let mut nominal_frontier=open_candidate_frontier(s,&witness)?;let initial_available=work.saturating_sub(initial.saturating_sub(parser_work)as u64);let mut available=initial_available;let result=candidates(s,&witness,&mut english,&mut dictionary,&mut nominal_frontier,&mut available,memory,cancel);s.total_work=s.total_work.saturating_add(initial_available.saturating_sub(available));let choices=match result{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{save_candidate_frontier(s,&witness,&nominal_frontier)?;s.blocker=if e.contains("memory")||e.contains("extent")||e.contains("grammar"){json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":e,"actualOriginalContextualNominalCandidatesRetained":true})}else{json!({"kind":"renewable-work-grant","minimumWork":work.saturating_mul(2),"detail":e,"actualOriginalContextualNominalCandidatesRetained":true})};return Ok(true);},Err(e)=>return Err(e)};s.answers.as_object_mut().map(|r|r.remove("actualContextualNominalCandidateFrontier"));if choices.is_empty()||document_only&&choices.iter().any(|r|r["record"]["kind"]!="document-question"){return Ok(false);}
 if witness["actualImplicitFragmentOperationUnchosen"]==true{
  // An independently acquired explicit current-time question about one
  // already selected goal may ask for status without authorizing resume.
  if assessment_compare::current_status_fragment(&witness)&&choices.len()==1&&choices[0]["currentSelectedTopic"]==true&&matches!(choices[0]["record"]["kind"].as_str(),Some("goal"|"task"|"conditional-goal"))&&choices[0]["sourceLexicalTopicProposals"].as_array().is_none_or(Vec::is_empty){let mut read=witness;read["operation"]=json!("reconsider");read["actualImplicitReadOnlyCurrentGoalStatusReference"]=json!(true);read["actualPositiveMatrixOperationNotExplicitlyExpressed"]=json!(true);return finish_review(s,&choices[0]["record"],read,&language,grant,cancel);}
  // A referential fragment can identify a previous topic without
  // expressing which operation the owner wants. Only a genuinely
  // read-only prior question can receive a new conditional reassessment;
  // never turn an implicit operation into resumption of an old goal/task.
  if choices.len()==1&&matches!(choices[0]["record"]["kind"].as_str(),Some("question"|"document-question"))&&choices[0]["sourceLexicalTopicProposals"].as_array().is_none_or(Vec::is_empty){let mut read=witness;read["operation"]=json!("reconsider");read["actualImplicitReadOnlyReconsiderationProposal"]=json!(true);read["actualPositiveMatrixOperationNotExplicitlyExpressed"]=json!(true);return replay(s,&choices[0]["record"],&read,grant,cancel);}
  let labels=choices.iter().filter_map(|r|r["record"]["originalText"].as_str()).collect::<Vec<_>>();
  let lead=match language.as_str(){"fr"=>"Que voulez-vous faire au sujet de ce contexte précédent ?", "de"=>"Was möchtest du in Bezug auf dieses frühere Thema tun?", "ja"=>"以前の対象について何を行いたいですか？",_=>"What would you like to do with that earlier topic?"};
  s.meaning=json!({"act":"source-conversation-clarification","actualReferencedContextCandidates":choices,"actualOriginalImplicitOperationUnresolved":true,"externalEffectsAuthorized":false});s.answers=json!({"status":"clarification","actualNoPriorOperationSelected":true,"externalEffectsAuthorized":false});s.responses.push(json!({"text":format!("{lead} {}",labels.join(" / ")),"basis":"exact-prior-topic-with-unresolved-matrix-operation"}));s.language=language;s.phase="done".into();s.pending=None;s.blocker=Value::Null;return Ok(true);
 }
 if witness["operation"]=="compare"&&!assessment_compare::paired(&witness)&&choices.len()==2&&choices.iter().all(|r|r["sourceLexicalTopicProposals"].as_array().is_none_or(Vec::is_empty)){return compare(s,&choices.iter().map(|r|r["record"].clone()).collect::<Vec<_>>(),&witness,grant,cancel);}
 if choices.len()==1&&choices[0]["sourceLexicalTopicProposals"].as_array().is_none_or(|v|v.is_empty()){return replay(s,&choices[0]["record"],&witness,grant,cancel);}
 if live{return clarify_live(s,witness,choices,language);}
 offer(s,witness,choices)
}
pub(super) fn roots_pending(s:&Interaction)->BTreeSet<String>{let mut out=roots(&s.discourse[PENDING]);out.extend(super::proposition_alignment::roots_pending(s));out}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{let pending=&s.discourse[PENDING];if roots_pending(s).is_disjoint(removed){pending.clone()}else{Value::Null}}
