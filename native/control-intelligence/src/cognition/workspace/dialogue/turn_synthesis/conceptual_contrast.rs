//! Comparison is an objective over concept relations, not a request for an
//! unranked dictionary inventory. Keep competing source meanings, derive
//! contextual contrast from the actual other concept and its source
//! definition, and never identify a possible reading with the owner's
//! independently established intent.
use super::*;

fn concept_words(s:&str)->Vec<String>{s.split(|c:char|!c.is_alphanumeric()&&c!='-').filter(|v|!v.is_empty()).map(str::to_lowercase).collect()}
fn sense_rows(v:&Value)->&[Value]{v["sourceSenseCandidates"].as_array().map(Vec::as_slice).unwrap_or(&[])}
fn exact_gloss(v:&Value)->Option<&str>{v["actualExactOriginalDefinition"].as_str().filter(|v|!v.trim().is_empty())}
fn exact_members(v:&Value)->Vec<&str>{v["originalConcept"]["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str).collect()}
fn lexical_pos(term:&Value)->&str{match term["headPartOfSpeech"].as_str(){Some("VERB")=>"v",Some("ADJ")=>"a",Some("ADV")=>"r",_=>"n"}}
fn present_label(c:&Value)->String{c["actualOriginalLookupForm"].as_str().or_else(||c["originalTerm"]["nominalLookupText"].as_str()).unwrap_or("").into()}
/// Reconstruct semantic-bearing source context using the acquired native
/// grammatical roles. A determiner, auxiliary or grammatical relative
/// marker cannot become semantic evidence just because an empirical lexical
/// overlap scorer assigned it a high missing-frequency weight.
fn definition_context(model:&control_language_structure::StructureModel,source:&str,b:&mut Budget,c:&AtomicBool)->Result<Option<(String,Value)>,String>{
 if !b.take(c)?{return Ok(None);}
 let m=if model.language=="en"{model}else{match control_language_structure::embedded::model(b.memory/2){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}};
 let graph=match control_language_structure::analyze(m,source,b.memory/2,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 if graph["originalSha256"]!=asterion_store::persistence::hash(source.as_bytes()){return Err("E_INTEGRITY: original comparator definition changed during structural projection".into());}
 let mut terms=vec![];let mut selected=vec![];
 for node in graph["tokens"].as_array().into_iter().flatten(){let role=node["relation"].as_str().unwrap_or("");let part=pos(node);if !matches!(part,"NOUN"|"PROPN"|"VERB"|"ADJ"|"ADV"|"NUM")||matches!(role,"aux"|"aux:pass"|"cop"|"det"|"case"|"mark"|"cc"|"punct"){continue;}
  let Some(a)=node["byteSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok())else{continue;};let Some(z)=node["byteSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok())else{continue;};let Some(text)=source.get(a..z).filter(|v|*v==word(node))else{continue;};
  terms.push(text.to_lowercase());selected.push(json!({"actualOriginalDefinitionToken":text,"actualOriginalByteSpan":[a,z],"actualNativePartOfSpeech":part,"actualNativeDependencyRole":role}));
 }
 if terms.is_empty(){return Ok(None);}let proof=json!({"actualOriginalDefinitionSha256":graph["originalSha256"],"actualOriginalDefinitionStructureModelRevision":m.revision,"actualOriginalSemanticContextTokens":selected,"actualGrammaticalTokensNotUsedAsSemanticSenseEvidence":true,"actualOriginalMeaningNotEstablishedByStructureAlone":true});
 if !b.keep(&proof)?{return Ok(None);}Ok(Some((terms.join(" "),proof)))
}
fn bridge_score(v:&Value)->u64{v["actualSourceBridgeScore"].as_u64().unwrap_or(0)}
/// Reopen an exact phrase occurring inside one original definition, then
/// look for its actually attested relation to the other original definition.
/// A generic source hierarchy distance alone cannot decide which sense of
/// a polysemous term the comparison connects.
fn phrase_bridges(left:&[Value],right:&Value,context_terms:&str,english:&mut Lexical,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Value>,bool),String>{
 let Some(context)=exact_gloss(right)else{return Ok((vec![],false));};let target=concept_words(context_terms).into_iter().collect::<BTreeSet<_>>();
 let token_sets=left.iter().map(|sense|exact_gloss(sense).map(concept_words).unwrap_or_default()).collect::<Vec<_>>();
 let max_length=token_sets.iter().map(Vec::len).max().unwrap_or(0);
 let total=token_sets.iter().map(|v|v.len().saturating_mul(v.len().saturating_sub(1))/2).fold(0usize,usize::saturating_add);
 let mut acquired=BTreeMap::<String,Value>::new();let mut out=vec![];let mut evaluated=0usize;
 let start=std::time::Instant::now();
 // Fairly reopen contiguous phrases across competing senses, rather than
 // monopolizing the grant on the first glossary. Optional evidence work
 // yields at a cooperative quantum; unvisited scopes are not excluded.
 for length in 2..=max_length{let mut layer_supported=BTreeSet::<String>::new();
  for at in 0..max_length{for (i,tokens)in token_sets.iter().enumerate(){if at+length>tokens.len(){continue;}
   if !b.take(c)?||start.elapsed()>=std::time::Duration::from_secs(3){return Ok((out,false));}
   evaluated+=1;let phrase=tokens[at..at+length].join(" ");
   let evidence=if let Some(v)=acquired.get(&phrase){v.clone()}else{
    let exists=match english.exact_lexeme_evidence(&phrase,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok((out,false)),Err(e)=>return Err(e)};
    let v=if exists.is_some(){match english.lookup(&phrase,None,context_terms,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok((out,false)),Err(e)=>return Err(e)}}else{Value::Null};
    if !b.keep(&v)?{return Ok((out,false));}acquired.insert(phrase.clone(),v.clone());v
   };
   let Some(rows)=evidence["senses"].as_array()else{continue;};let Some(best)=rows.first()else{continue;};
   if best["contextScore"].as_u64().unwrap_or(0)==0||rows.get(1).is_some_and(|r|r["contextScore"]==best["contextScore"]){continue;}
   let shared=best["definitionMatches"].as_array().into_iter().flatten().chain(best["memberMatches"].as_array().into_iter().flatten()).filter_map(Value::as_str).filter(|v|target.contains(*v)).map(str::to_owned).collect::<BTreeSet<_>>();
   if shared.is_empty(){continue;}
   let left_id=left[i]["synset"].as_str().unwrap_or("");let r=json!({"actualCandidateContrastSourceSense":left_id,"actualCounterpartOriginalSense":right["synset"],"actualExactDefinitionPhrase":phrase,"actualOriginalCandidateGlossTokenSpan":[at,at+length],"actualCandidateOriginalDefinition":exact_gloss(&left[i]),"actualCounterpartOriginalDefinition":context,"actualOriginalSharedDefinitionWords":shared,"actualOriginalLexicalPhraseSense":best,"actualSourceBridgeScore":best["contextScore"],"actualSourceBridgeNotOwnerSenseProof":true});
   if !b.keep(&r)?{return Ok((out,false));}layer_supported.insert(left_id.into());out.push(r);
  }}
  if layer_supported.len()==1&&!out.is_empty(){return Ok((out,evaluated==total));}
 }
 Ok((out,true))
}
fn render(language:&str,a:&str,b:&str,av:&Value,bv:&Value,conditional:bool,more_a:usize,more_b:usize)->String{
 let x=exact_gloss(av).unwrap_or("");let y=exact_gloss(bv).unwrap_or("");let additional=more_a+more_b;
 match language{
  "fr"=>format!("{}\n• {a} : {}\n• {b} : {}{}",if conditional{"Dans le sens auquel les sources donnent ici le plus de poids, la distinction est la suivante :"}else{"La distinction est la suivante :"},original_gloss("fr",x),original_gloss("fr",y),if additional>0{"\nD'autres sens sont attestés ; cette comparaison ne suppose pas qu'ils s'appliquent ici."}else{""}),
  "de"=>format!("{}\n• {a}: {}\n• {b}: {}{}",if conditional{"In der hier durch die Quellen am besten gestützten Lesart ist der Unterschied:"}else{"Der Unterschied ist:"},original_gloss("de",x),original_gloss("de",y),if additional>0{"\nAndere Bedeutungen sind belegt; sie werden hier nicht vorausgesetzt."}else{""}),
  "ja"=>format!("{}\n・{a}：{}\n・{b}：{}{}",if conditional{"原資料がここで支持する意味では、違いは次のとおりです。"}else{"違いは次のとおりです。"},original_gloss("ja",x),original_gloss("ja",y),if additional>0{"\nほかの意味もありますが、ここではその意味とは断定しません。"}else{""}),
  _=>format!("{}\n• {a}: {x}.\n• {b}: {y}.{}",if conditional{"In the source-supported reading of these terms, the distinction is:"}else{"The distinction is:"},if additional>0{"\nOther senses are possible; this comparison does not assume those meanings."}else{""})
 }
}
/// Ranks competing senses against the actual unique counterpart in the
/// comparison. A separately learned local bag-context contribution and
/// independently reopened source-phrase relations are alternative evidence.
/// A disagreement remains unresolved instead of becoming a guessed fact.
pub(super) fn focused(model:&control_language_structure::StructureModel,graph:&Value,concepts:&[Value],english:&mut Lexical,b:&mut Budget,c:&AtomicBool)->Result<Option<(String,Value)>,String>{
 let [a,z]=concepts else{return Ok(None);};let left=sense_rows(a);let right=sense_rows(z);if left.is_empty()||right.is_empty(){return Ok(None);}
 let language=model.language.as_str();let label_a=present_label(a);let label_z=present_label(z);
 if left.len()==1&&right.len()==1&&a["actualWholeOriginalNominalRepresented"]==true&&z["actualWholeOriginalNominalRepresented"]==true{
  return Ok(Some((render(language,&label_a,&label_z,&left[0],&right[0],false,0,0),json!({"actualOriginalConceptComparisonSelectedFirstSourceSense":left[0]["synset"],"actualOriginalConceptComparisonSelectedSecondSourceSense":right[0]["synset"],"actualUniqueSourceCandidatePair":true,"actualOriginalIndependentContextualOwnerSenseEstablished":false,"externalEffectsAuthorized":false}))));
 }
 let (ambiguous,other,reverse)=if left.len()>1&&right.len()==1&&z["actualOriginalUniqueSourceLexicalCandidate"]==true{(a,&right[0],false)}else if right.len()>1&&left.len()==1&&a["actualOriginalUniqueSourceLexicalCandidate"]==true{(z,&left[0],true)}else{return Ok(None);};
 if ambiguous["actualWholeOriginalNominalRepresented"]!=true{return Ok(None);}let candidates=sense_rows(ambiguous);let Some(context)=exact_gloss(other)else{return Ok(None);};let Some((context_terms,context_roles))=definition_context(model,context,b,c)?else{return Ok(None);};
 let mut learned=Value::Null;let mut prior=None;let mut source_choice=None;let mut direct_context=Value::Null;
 if language=="en"{let term=&ambiguous["originalTerm"];let lemma=ambiguous["actualOriginalLookupForm"].as_str().unwrap_or("");let nodes=graph["tokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  if lemma.split_whitespace().count()==1&&b.take(c)?{if let Some(index)=nodes.iter().position(|v|v["id"]==term["actualOriginalHeadTokenId"]){let words=nodes.iter().map(|n|word(n).to_owned()).collect::<Vec<_>>();let source_words=concept_words(&context_terms);let mut bank=control_language_structure::contextual_sense::Bank::new(b.memory/2);
    match bank.rank_with_linked_source_context(lemma,lexical_pos(term),&words,index,&source_words,c){
     Ok(r)=>{if b.keep(&r)?{learned=r;let rows=learned["actualLinkedSourceRankings"].as_array().map(Vec::as_slice).unwrap_or(&[]);if let Some(top)=rows.first().filter(|v|v["actualLinkedSourceScoreContribution"].as_f64().unwrap_or(0.)>0.&&v["actualLinkedSourceFitEvidence"].as_array().is_some_and(|a|!a.is_empty())&&rows.get(1).is_none_or(|other|v["score"]!=other["score"])){
       let id=top["synset"].as_str().unwrap_or("");if candidates.iter().any(|r|r["synset"]==id){prior=Some(id.to_owned());}
     }}},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e)
    }
  }}
 }
 // The source lexicon already supports direct context-conditioned
 // definition comparison; only reopen nested phrases when the direct
 // evidence is not decisive.
 if language=="en"&&b.take(c)?{
  let lemma=ambiguous["actualOriginalLookupForm"].as_str().unwrap_or("");
  match english.lookup(lemma,Some(lexical_pos(&ambiguous["originalTerm"])),&context_terms,c){
   Ok(r)=>{if b.keep(&r)?{direct_context=r;if direct_context["uniqueContextRank"]==true{
    if let Some(top)=direct_context["senses"].as_array().and_then(|v|v.first()){
     if let Some(id)=top["lexicalSense"]["synset"].as_str().filter(|id|candidates.iter().any(|r|r["synset"]==*id)){source_choice=Some(id.to_owned());}
    }
   }}},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e)
  }
 }
 let (bridge_evidence,bridge_complete)=if source_choice.is_none(){phrase_bridges(candidates,other,&context_terms,english,b,c)?}else{(vec![],false)};
 if source_choice.is_none(){
  let mut scores=BTreeMap::<String,u64>::new();for row in &bridge_evidence{if let Some(id)=row["actualCandidateContrastSourceSense"].as_str(){let total=scores.entry(id.into()).or_default();*total=(*total).max(bridge_score(row));}}
  let mut order=scores.iter().collect::<Vec<_>>();order.sort_by(|(a,x),(b,y)|y.cmp(x).then(a.cmp(b)));
  if let Some((id,score))=order.first().copied(){if *score>0&&order.get(1).is_none_or(|(_,other)|*score!=**other){source_choice=Some(id.clone());}}
 }
 let mut choices=Vec::<String>::new();if let Some(source)=&source_choice{choices.push(source.clone());}if let Some(learned)=&prior{if !choices.contains(learned){choices.push(learned.clone());}}
 if choices.is_empty(){return Ok(None);}
 let mut alternatives=vec![];let mut alternatives_text=vec![];
 for id in &choices{let Some(sense)=candidates.iter().find(|r|r["synset"]==*id)else{continue;};let(first,second)=if reverse{(other,sense)}else{(sense,other)};
  alternatives.push(json!({"actualOriginalSelectedFirstSourceSense":first["synset"],"actualOriginalSelectedSecondSourceSense":second["synset"],"actualAlternativeIsSourcePhraseSupported":source_choice.as_ref()==Some(id),"actualAlternativeIsLearnedContextSupported":prior.as_ref()==Some(id)}));
  alternatives_text.push(render(language,&label_a,&label_z,first,second,true,left.len()-1,right.len()-1));
 }
 if alternatives.is_empty(){return Ok(None);}
 let evidence=json!({"schema":"asterion.control.actual-linked-concept-comparison/1","actualOriginalSelectedFirstSourceSense":if alternatives.len()==1{alternatives[0]["actualOriginalSelectedFirstSourceSense"].clone()}else{Value::Null},"actualOriginalSelectedSecondSourceSense":if alternatives.len()==1{alternatives[0]["actualOriginalSelectedSecondSourceSense"].clone()}else{Value::Null},"actualOriginalCompetingContrastInterpretations":alternatives,"actualSourceAndLearnedContextDisagreementRetained":choices.len()>1,"actualExactOtherSourceConcept":other["originalConcept"],"actualSourceLinkedDefinitionRoleProjection":context_roles,"actualLearnedLinkedContextProposal":learned,"actualDirectCounterpartDefinitionContext":direct_context,"actualSourceAttestedDefinitionBridges":bridge_evidence,"actualAllPossibleOriginalDefinitionPhrasesExamined":bridge_complete,"actualLearnedPreferredSense":prior,"actualSourcePhrasePreferredSense":source_choice,"actualUnselectedSourceSensesRetained":true,"actualOriginalIndependentContextualOwnerSenseEstablished":false,"actualDefinitionComparisonNotWorldFact":true,"externalEffectsAuthorized":false});
 if !b.keep(&evidence)?{return Ok(None);}
 let text=if alternatives_text.len()==1{alternatives_text.remove(0)}else{let lead=match language{"fr"=>"Deux interprétations de la comparaison restent possibles.","de"=>"Zwei Lesarten dieses Vergleichs bleiben möglich.","ja"=>"この比較には二つの解釈が考えられます。",_=>"There are two supported readings of the comparison; they are not interchangeable."};format!("{lead}\n\n{}",alternatives_text.join("\n\n"))};
 Ok(Some((text,evidence)))

}
