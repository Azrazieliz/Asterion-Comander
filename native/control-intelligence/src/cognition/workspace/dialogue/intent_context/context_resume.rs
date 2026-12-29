//! Shared long-context continuation: an acquired source utterance chooses a
//! discourse operation over a live retained issue, then resumes the original
//! native query/goal/branch rather than treating the follow-up as a new task.
//! Selection, factual evidence, provisional assumptions and action authority
//! remain separate. Lexical affinity is proposal evidence, not identity.
use super::*;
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
const OPS:[(&str,&[&str]);9]=[("explain",&["explain","clarify","justify","reason","explanation"]),("reconsider",&["reconsider","reassess","review","revisit","reevaluate","evaluate","update","check"]),("continue",&["continue","resume","proceed","advance","progress","remaining","remain"]),("compare",&["compare","contrast","difference","different","similarity"]),("refer",&["answer","question","goal","objective","project","task","issue","scenario","assumption","topic","report","document","source","specification"]),("prior-reference",&["earlier","prior","former","preceding"]),("previous-reference",&["previous","preceding"]),("latest-reference",&["latest","recent","most recent"]),("current-reference",&["current","present","ongoing"])];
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
fn source_reading(s:&Interaction,language:&str,model:&control_language_structure::StructureModel,g:&Value,interrupted_delivery:&Value,cache:&mut ContextConceptCache,english:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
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
  let roles=concepts(language,model,n,cache,english,dictionary,memory,cancel)?;if ["explain","reconsider","continue","compare"].iter().any(|k|roles.contains_key(*k)){local_operation=true;break;}
 }
 let possible_conditional=question&&children(nodes,rid).any(|n|rel(n)=="advcl"&&pos(n)=="VERB");
 let possible_fragment=question&&matches!(pos(root),"NOUN"|"PROPN"|"PRON"|"ADV"|"ADJ");
 if !local_operation&&!possible_conditional&&!possible_fragment{return Ok(None);}
 let mut operators=BTreeMap::new();let mut reference_tokens=vec![];let mut deictic=false;let mut explicit_previous=false;let mut temporal_qualifiers=BTreeMap::<String,Value>::new();let mut nominal_spans=vec![];
 for n in nodes{
  let mut generic_nominal=false;
  if n["tag"].as_str().is_some_and(|t|t.contains("PronType=Dem")||pos(n)=="PRON"&&t.contains("PronType=Prs")&&t.contains("Person=3"))||language=="en"&&pos(n)=="PRON"&&matches!(word(n).to_ascii_lowercase().as_str(),"it"|"they"|"them"|"this"|"that"|"those"){deictic=true;reference_tokens.push(json!({"sourceSpan":n["byteSpan"],"sourceText":word(n),"role":"demonstrative-reference"}));}
  if n["tag"].as_str().is_some_and(|t|t.contains("Poss=Yes"))&&pos(n)=="DET"{reference_tokens.push(json!({"sourceSpan":n["byteSpan"],"sourceText":word(n),"role":"possessive-reference"}));}
  if matches!(pos(n),"VERB"|"ADV"|"ADJ"|"NOUN"){
   let roles=concepts(language,model,n,cache,english,dictionary,memory,cancel)?;generic_nominal=roles.contains_key("refer")||id(n)==Some(rid)&&!roles.is_empty();
   for(k,v)in roles{if k=="refer"{reference_tokens.push(v);}else if matches!(k.as_str(),"prior-reference"|"previous-reference"|"latest-reference"|"current-reference"){
    // The acquired temporal adjective/adverb must qualify a reference or
    // the matrix operation, rather than a new independent event clause.
    let attaches=n["head"].as_u64()==Some(rid)||id(n)==Some(rid)||nodes.iter().any(|head|head["id"]==n["head"]&&matches!(pos(head),"NOUN"|"PROPN")&&matches!(rel(n),"amod"|"advmod"));if attaches{explicit_previous|=matches!(k.as_str(),"prior-reference"|"previous-reference");temporal_qualifiers.insert(k,v.clone());reference_tokens.push(v);}
   }else if id(n)==Some(rid)||n["head"].as_u64()==Some(rid)&&matches!(rel(n),"advmod"|"amod"|"obj"|"nsubj"){operators.insert(k,v);}}

  }
  if matches!(pos(n),"NOUN"|"PROPN")&&!matches!(rel(n),"compound"|"flat"|"fixed"){
   let Some(i)=id(n)else{continue;};let ids=subtree(nodes,i);if nodes.iter().any(|q|id(q).is_some_and(|j|ids.contains(&j))&&pos(q)=="VERB"){continue;}
   if let Some((a,b))=span(nodes,&ids,&s.text){let mut components=vec![];for q in nodes.iter().filter(|q|id(q).is_some_and(|j|ids.contains(&j))){let tag=q["tag"].as_str().unwrap_or("");if (matches!(pos(q),"DET"|"PUNCT")&&!tag.contains("PronType=Tot")&&!tag.contains("PronType=Neg")&&!tag.contains("Poss=Yes"))||rel(q)=="case"||generic_nominal&&id(q)==Some(i){continue;}if generic_nominal&&matches!(pos(q),"ADJ"|"ADV"){let roles=concepts(language,model,q,cache,english,dictionary,memory,cancel)?;if ["prior-reference","previous-reference","latest-reference","current-reference"].iter().any(|k|roles.contains_key(*k)){continue;}}components.push(json!({"text":word(q),"span":q["byteSpan"],"role":q["relation"],"partOfSpeech":q["partOfSpeech"]}));}let content=normalize(&components.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(" "));nominal_spans.push(json!({"originalText":s.text.get(a..b),"sourceSpan":[a,b],"head":word(n),"originalPartOfSpeech":pos(n),"genericContextReference":generic_nominal&&content.is_empty(),"actualNominalContentLabel":content,"actualOriginalContentComponents":components,"genericHeadRemovedForTopicQualifier":generic_nominal,"originalNominalSynsets":cached_senses(cache,language,&word(n).to_lowercase(),"n",english,dictionary,cancel)?}));}
  }
 }
 // Conditional clause is allowed to supply a new isolated assumption;
 // an unrelated embedded objective must use ordinary full source inference.
 let mut conditional=Value::Null;
 if matches!(language,"en"|"fr"|"de")&&question{
  for sub in children(nodes,rid).filter(|n|rel(n)=="advcl"&&pos(n)=="VERB"){
   let Some(sid)=id(sub)else{continue;};let markers=children(nodes,sid).filter(|n|rel(n)=="mark"&&id(n).is_some_and(|i|children(nodes,i).next().is_none())&&control_language_structure::conceptual_roles::subordinate_marker_candidates(language,n,false)==["conditional-trigger"]).collect::<Vec<_>>();let [mark]=markers.as_slice()else{continue;};let Some(mi)=id(mark)else{continue;};
   let mut ids=subtree(nodes,sid);ids.remove(&mi);ids.retain(|i|nodes.iter().find(|n|id(n)==Some(*i)).is_some_and(|n|pos(n)!="PUNCT"));
   let Some((a,b))=span(nodes,&ids,&s.text)else{continue;};let Some(raw)=s.text.get(a..b)else{continue;};
   let admission=if language=="en"{scenario_reasoning::read_context_assumption(s,raw,memory,cancel)?}else{
    let Some(row)=foreign_roles::repair_reading(s,raw,language,&json!({"memoryBytes":memory}),cancel)?else{continue;};if row["meaning"]["act"]!="assert"||row["sourceEvidence"]["completeSourceCoverage"]!=true{continue;}Some((atoms(&row["meaning"])? ,row))
   };let Some((assumptions,receipt))=admission else{continue;};
   if assumptions.is_empty()||assumptions.iter().any(|a|a.validate(true).is_err()){continue;}
   if !conditional.is_null(){return Ok(None);}
   conditional=json!({"assumptions":assumptions,"originalSourceSpan":[a,b],"originalMarkerSpan":mark["byteSpan"],"originalAssumptionEvidence":receipt,"sourceLanguage":language,"isolatedHypotheticalOnly":true});
  }
 }
 let prior=temporal_qualifiers.contains_key("prior-reference")||temporal_qualifiers.contains_key("previous-reference");let latest=temporal_qualifiers.contains_key("latest-reference");let current=temporal_qualifiers.contains_key("current-reference");if [prior,latest,current].into_iter().filter(|x|*x).count()>1{return Ok(None);}let temporal=if temporal_qualifiers.contains_key("previous-reference"){"previous"}else if prior{"prior"}else if latest{"latest"}else if current{"current"}else{"unspecified"};
 let referential_fragment=operators.is_empty()&&conditional.is_null()&&question&&(deictic||explicit_previous||temporal!="unspecified")&&!reference_tokens.is_empty()&&!nodes.iter().any(|n|pos(n)=="VERB"&&n["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Fin")))&&matches!(pos(root),"NOUN"|"PROPN"|"PRON"|"ADV"|"ADJ");
 if operators.is_empty()&&conditional.is_null()&&!referential_fragment{return Ok(None);}if operators.len()>1&&conditional.is_null(){return Ok(None);}
 // Existing bare queries and actual new objectives stay on their ordinary
 // routes; continuation must contain acquired reference or explicit context.
 // Actual reviewed interruption can supply the original prior
 // referent for an acquired native continuation operator even when the
 // owner needs only a short utterance. This is discourse context, not
 // a lexical shortcut or authority to repeat an old command.
 let delivery_reference=operators.contains_key("continue")&&conditional.is_null()&&matches!(temporal,"unspecified"|"current")&&interrupted_delivery["actualInterruptedNativeSemanticFrontierDigest"].is_string()&&
   nominal_spans.iter().all(|n|n["genericContextReference"]==true||n["actualNominalContentLabel"].as_str().unwrap_or("").is_empty());
 let contract=control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null);
 let target_content=if conditional.is_null()&&!operators.is_empty(){super::proposition_alignment::target_content(&contract,rid,language)}else{None};
 if !deictic&&!explicit_previous&&reference_tokens.is_empty()&&!delivery_reference&&target_content.is_none(){return Ok(None);}
 if conditional.is_null()&&nodes.iter().any(|n|n["head"].as_u64()==Some(rid)&&matches!(rel(n),"advcl"|"ccomp"|"xcomp")&&pos(n)=="VERB"){
  let Some(target)=target_content.as_ref()else{return Ok(None);};let covered=target["actualOriginalReferentialContentTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
  if nodes.iter().any(|n|n["head"].as_u64()==Some(rid)&&matches!(rel(n),"advcl"|"ccomp"|"xcomp")&&pos(n)=="VERB"&&id(n).is_none_or(|i|!covered.contains(&i))){return Ok(None);}
 }
 let op=if !conditional.is_null(){"hypothetical-reconsideration"}else if operators.contains_key("compare"){"compare"}else if operators.contains_key("explain"){"explain"}else if operators.contains_key("reconsider"){"reconsider"}else{"continue"};
 Ok(Some(json!({"operation":op,"sourceLanguage":language,"acquiredOperationWitnesses":operators,"sourceReferenceTokens":reference_tokens,"sourceDeicticReference":deictic,"explicitPriorReference":explicit_previous,"temporalReferenceScope":temporal,"acquiredTemporalReferenceWitnesses":temporal_qualifiers,"sourceNominalSpans":nominal_spans,"conditional":conditional,"originalStructure":g,"originalSourceObligationContract":contract,"actualPropositionalReferenceContent":target_content, "sourceReferentialFragment":referential_fragment,"actualInterruptedNativeSemanticDelivery":if delivery_reference{interrupted_delivery.clone()}else{Value::Null},"wholeOriginalMeaningNotAssumed":true})))
}
pub(super) fn eligibility(op:&str,row:&Value)->bool{if row["kind"]=="document-question"{return matches!(op,"explain"|"reconsider"|"continue");}if row["kind"]=="conditional-goal"{return matches!(op,"explain"|"reconsider"|"continue"|"compare");}match op{"explain"|"hypothetical-reconsideration"=>row["kind"]=="question"||op=="explain"&&row["kind"]=="goal","compare"=>matches!(row["kind"].as_str(),Some("question"|"goal"|"task"|"scenario")),_=>matches!(row["kind"].as_str(),Some("question"|"goal"|"task"))}}
fn candidates(s:&Interaction,witness:&Value,english:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let op=witness["operation"].as_str().unwrap_or("");let interrupted_goal=witness["actualInterruptedNativeSemanticDelivery"]["actualOriginalInterruptedGoalSource"].as_str();let raw=normalize(&s.text);let tokens=raw.split_whitespace().collect::<Vec<_>>();let active=s.discourse[FIELD]["currentIntentIdentities"].as_array().cloned().unwrap_or_default();
 let stack=s.discourse[FIELD]["topicStack"].as_array().cloned().unwrap_or_default();let chronology=super::super::conversation_graph::retained_source_order(s);let temporal=witness["temporalReferenceScope"].as_str().unwrap_or("unspecified");let active_positions=rows(s).iter().filter(|r|active.contains(&r["identity"])).filter_map(|r|r["originalSource"].as_str().and_then(|src|chronology.iter().position(|v|v==src))).collect::<Vec<_>>();let anchor=active_positions.iter().copied().min().or_else(||(!chronology.is_empty()).then_some(0));let mut exact=vec![];let mut interrupted=vec![];let mut recent=vec![];let mut prior=vec![];let mut lexical_proposals=vec![];let mut lexical_memo=BTreeMap::<(String,String,String,String),Option<Value>>::new();let mut sense_memo=BTreeMap::<(String,String),BTreeSet<String>>::new();let source_language=witness["sourceLanguage"].as_str().unwrap_or("");
 for row in rows(s).into_iter().filter(|r|eligibility(op,r)){
  let entities=row["entities"].as_array().into_iter().flatten().filter_map(Value::as_str).map(normalize).filter(|v|!v.is_empty()).collect::<Vec<_>>();
  let overlap=entities.iter().filter(|name|{let words=name.split_whitespace().collect::<Vec<_>>();!words.is_empty()&&tokens.windows(words.len()).any(|w|w==words.as_slice())}).cloned().collect::<Vec<_>>();
  let label=normalize(row["originalText"].as_str().unwrap_or(""));let label_words=label.split_whitespace().collect::<Vec<_>>();let named=!label_words.is_empty()&&tokens.windows(label_words.len()).any(|w|w==label_words.as_slice());
  let current=active.iter().any(|v|v==&row["identity"]);let position=row["originalSource"].as_str().and_then(|src|chronology.iter().position(|v|v==src));
  // Earlier/later is relative to verified conversational source order. If
  // the retained graph no longer contains an ordering witness, do not infer
  // chronology from lexical affinity, task identity or hash ordering.
  let eligible_time=match temporal{"current"=>current,"prior"|"previous"=>!current&&position.is_some_and(|p|anchor.is_some_and(|a|p>a)),"latest"=>position.is_some(),_=>true};if !eligible_time{continue;}
  let topic=stack.iter().any(|v|v["identity"]==row["identity"]);
  let mut new_nominal=vec![];let mut lexical_matches=vec![];let mut exact_document_topics=vec![];let target_language=row["originalSourceLanguage"].as_str().unwrap_or("");
  let original_mentions=row["actualOriginalNominalRoleMentions"].as_array().cloned().unwrap_or_else(||original_nominal_mentions(row["originalText"].as_str().unwrap_or(""),&row["originalSourceObligationContract"]));
  let mut retained_labels=entities.iter().map(|e|(e.clone(),json!({"retainedSemanticParticipant":e}))).collect::<BTreeMap<_,_>>();for m in original_mentions{if let Some(value)=m["normalizedContentLabel"].as_str().filter(|v|!v.is_empty()){retained_labels.entry(value.to_owned()).or_insert(m);}}
  for n in witness["sourceNominalSpans"].as_array().into_iter().flatten().filter(|n|n["genericContextReference"]!=true){
   let phrase=normalize(n["actualNominalContentLabel"].as_str().unwrap_or(""));if phrase.is_empty(){continue;}
   // A new hypothetical clause is represented separately, not silently
   // consumed as a qualifier of the earlier objective.
   if witness["operation"]=="hypothetical-reconsideration"&&n["sourceSpan"][0].as_u64().unwrap_or(0)>=witness["conditional"]["originalSourceSpan"][0].as_u64().unwrap_or(u64::MAX){continue;}
   let words=phrase.split_whitespace().collect::<Vec<_>>();let source_words=label.split_whitespace().collect::<Vec<_>>();let exact_span=!words.is_empty()&&source_words.windows(words.len()).any(|w|w==words.as_slice());
   let proper=n["actualOriginalContentComponents"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|r|r["partOfSpeech"]=="PROPN"));let exact_language=source_language==target_language||proper||target_language.is_empty();
   if let Some(target)=retained_labels.get(&phrase).filter(|_|exact_language){exact_document_topics.push(json!({"originalReference":n,"actualRetainedFullNominalRole":target,"exactWholeNominalLabel":phrase,"notEntityIdentity":true}));continue;}
   // Legacy document questions may not retain a grammar contract. The
   // entire normalized content phrase, not just its head, must occur in
   // the original question bytes. This is topic evidence only.
   if exact_span&&exact_language&&row["kind"]=="document-question"{exact_document_topics.push(json!({"originalReference":n,"exactPriorOriginalQuestionWholePhrase":phrase,"notEntityIdentity":true}));continue;}
   let mut mapped=vec![];if !matches!(source_language,"en"|"fr"|"de"|"ja")||!matches!(target_language,"en"|"fr"|"de"|"ja"){new_nominal.push(n.clone());continue;}
   for (target,target_origin) in &retained_labels{if target.split_whitespace().count()>8||words.len()>8{continue;}let key=(source_language.to_owned(),phrase.clone(),target_language.to_owned(),target.clone());
    if !lexical_memo.contains_key(&key){if lexical_memo.len()>=128{return Ok(vec![]);}let mut exact_senses=|language:&str,label:&str|->Result<BTreeSet<String>,String>{let k=(language.to_owned(),label.to_owned());if let Some(v)=sense_memo.get(&k){return Ok(v.clone());}let v=lexical_senses(language,label,"n",english,dictionary,cancel)?;if sense_memo.len()<512{sense_memo.insert(k,v.clone());}Ok(v)};
     let x=exact_senses(source_language,&phrase)?;let y=exact_senses(target_language,target)?;let common=x.intersection(&y).cloned().collect::<Vec<_>>();let proof=if !common.is_empty(){Some(json!({"actualWholePhraseSharedOriginalConcepts":common,"fullLexicalComponentCoverage":true,"uniqueComponentRoleAlignment":true,"senseNotSelected":true}))}else if source_language!=target_language&&(words.len()>1||target.split_whitespace().count()>1){
      // A component overlap is only a cheap admission to the independent
      // full source-role matcher; never itself an equivalence or selection.
      let mut overlap=false;for a in &words{let left=exact_senses(source_language,a)?;if left.is_empty(){continue;}for b in target.split_whitespace(){let right=exact_senses(target_language,b)?;if !left.is_disjoint(&right){overlap=true;break;}}if overlap{break;}}
      if !overlap{None}else if source_language=="en"{cross_context_correction::nominal_equivalence(target_language,target,&phrase,dictionary,english,cancel)?}else if target_language=="en"{cross_context_correction::nominal_equivalence(source_language,&phrase,target,dictionary,english,cancel)?}else{None}
     }else{None};lexical_memo.insert(key.clone(),proof);}
    if let Some(proof)=lexical_memo[&key].as_ref().filter(|p|p["fullLexicalComponentCoverage"]==true&&p["uniqueComponentRoleAlignment"]==true){mapped.push(json!({"newSourceMention":n,"retainedSourceTopicLabel":target,"actualRetainedNominalOrigin":target_origin,"originalSourceLanguages":[source_language,target_language],"actualWholePhraseLexicalEvidence":proof,"referenceIdentityNotEstablished":true}));}
   }
   if mapped.is_empty(){new_nominal.push(n.clone());}else{lexical_matches.extend(mapped);}
  }
  if !new_nominal.is_empty()&&op!="compare"{continue;}
  let evidence=json!({"record":row,"exactSourceEntityReferences":overlap,"exactPriorOriginalText":named,"exactDocumentQuestionTopicReferences":exact_document_topics,"currentSelectedTopic":current,"previouslySelectedTopic":topic,"sourceLexicalTopicProposals":lexical_matches,"actualRetainedConversationPosition":position,"temporalReferenceScope":temporal,"activeAnchorPosition":anchor,"conversationOrderNotWorldEventChronology":true,"lexicalSimilarityNotIdentity":true});
  if !lexical_matches.is_empty(){lexical_proposals.push(evidence);}else if named||!overlap.is_empty()||!exact_document_topics.is_empty(){exact.push(evidence);}else if op=="continue"&&interrupted_goal.is_some_and(|root|row["originalSource"]==root){interrupted.push(evidence);}else if current&&(witness["sourceDeicticReference"]==true||temporal=="current"){recent.push(evidence);}else if topic||witness["explicitPriorReference"]==true||temporal=="latest"{prior.push(evidence);}
 }
 let mut result=if !exact.is_empty(){exact}else if !interrupted.is_empty(){interrupted}else if !recent.is_empty(){recent}else if !lexical_proposals.is_empty(){lexical_proposals}else if witness["explicitPriorReference"]==true||temporal=="latest"{prior}else{vec![]};
 if matches!(temporal,"previous"|"latest")&&op!="compare"{if let Some(nearest)=result.iter().filter_map(|r|r["actualRetainedConversationPosition"].as_u64()).min(){result.retain(|r|r["actualRetainedConversationPosition"].as_u64()==Some(nearest));}}
 // Task and goal may be two views of the same original source. Prefer the
 // goal's actual native transition route when the requested operation is
 // deliberation, rather than inventing a duplicate project.
 result.sort_by_key(|r|(r["record"]["kind"]!="goal",r["record"]["originalSource"].to_string(),r["record"]["identity"].to_string()));
 // Sibling questions in one utterance have independent semantic scope;
 // only duplicate task/goal views of the same original command coalesce.
 result.dedup_by(|a,b|a["record"]["identity"]==b["record"]["identity"]||a["record"]["originalSource"]==b["record"]["originalSource"]&&[&a["record"]["kind"],&b["record"]["kind"]].into_iter().all(|k|matches!(k.as_str(),Some("task"|"goal"))));Ok(result)
}
/// A foreign assumption can affect a prior objective in another language
/// only through one independently qualified role mapping to a relevant
/// predicate/arity/polarity in its actual backward dependency graph.
fn hypothetical_role_projections(s:&Interaction,query:&[Atom],original:&[Atom],cancel:&AtomicBool)->(Vec<Atom>,Vec<Value>,BTreeSet<String>){
 let key=|a:&Atom|(a.predicate.clone(),a.arguments.len());let mut required=query.iter().map(key).collect::<BTreeSet<_>>();
 for _ in 0..32{let old=required.clone();for r in &s.knowledge.rules{if !r.epistemic.conditional()&&old.contains(&key(&r.conclusion)){required.extend(r.premises.iter().map(key));if required.len()>256{return(original.to_vec(),vec![],BTreeSet::new());}}}if old==required{break;}}
 let mut actual=original.to_vec();let mut receipts=vec![];let mut roots=BTreeSet::new();
 for a in original{if cancel.load(Ordering::Acquire){break;}if required.contains(&key(a)){continue;}
  let mut candidates=BTreeMap::<String,(Atom,Value)>::new();for row in role_equivalence_learning::correction_candidates(s,a,cancel){if row["sourceDisjointValidated"]!=true{continue;}let Ok(b)=decode::<Atom>(&row["atom"],"hypothetical role-equivalent proposition")else{continue;};if b.validate(true).is_err()||b.negative!=a.negative||!required.contains(&key(&b)){continue;}candidates.entry(b.key()).or_insert((b,row));}
  if candidates.len()!=1{if !candidates.is_empty(){receipts.push(json!({"originalAssumption":a,"competingRelevantRoleProjections":candidates.into_values().map(|(_,r)|r).collect::<Vec<_>>(),"projectionNotSelected":true}));}continue;}
  let(b,row)=candidates.into_values().next().unwrap();for edge in row["mappingPath"].as_array().into_iter().flatten(){for k in ["fitSources","heldoutSources"]{roots.extend(edge[k].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}
  if !actual.contains(&b){actual.push(b.clone());}receipts.push(json!({"originalAssumption":a,"projectedAssumption":b,"actualQualifiedRoleMapping":row,"isolatedBranchOnly":true,"originalSourcePreserved":true}));
 }
 (actual,receipts,roots)
}
fn replay(s:&mut Interaction,row:&Value,witness:&Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let Some(identity)=row["identity"].as_str()else{return Ok(false);};let language=witness["sourceLanguage"].as_str().unwrap_or("en");let op=witness["operation"].as_str().unwrap_or("");
 if op=="hypothetical-reconsideration"{
  let Some(question)=discourse_purpose::query_identity(s,identity)else{return Ok(false);};let query=&question["query"];if query["act"]!="query"{return Ok(false);}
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
fn offer(s:&mut Interaction,witness:Value,choices:Vec<Value>)->Result<bool,String>{
 let language=witness["sourceLanguage"].as_str().unwrap_or("en").to_owned();let recs=choices.iter().map(|r|json!({"identity":r["record"]["identity"],"kind":r["record"]["kind"],"originalSource":r["record"]["originalSource"],"originalText":r["record"]["originalText"],"sourceRoots":r["record"]["sourceRoots"],"originalTextSha256":r["record"]["originalTextSha256"],"actualOriginalIntentContractDigest":digest("control.source-resume-original-intent-contract",&r["record"]["originalSourceObligationContract"]).ok(),"selectionWitness":{"actualNativePropositionalReferenceAlignment":r["actualNativePropositionalReferenceAlignment"],"exactSourceEntityReferences":r["exactSourceEntityReferences"],"currentSelectedTopic":r["currentSelectedTopic"],"sourceLexicalTopicProposals":r["sourceLexicalTopicProposals"]}})).collect::<Vec<_>>();
 let mut pending=json!({"schema":RESUME_SCHEMA,"source":s.source,"originalUtterance":s.text,"sourceWitness":witness,"choices":recs});pending["digest"]=json!(pin(&pending)?);s.discourse[PENDING]=pending;
 let introduction=match language.as_str(){"fr"=>"À quel sujet précédent faites-vous référence ?","de"=>"Auf welches frühere Thema beziehen Sie sich?","ja"=>"どの以前の話題を指していますか？",_=>"Which earlier question or objective are you referring to?"};
 let text=format!("{introduction}\n{}",recs.iter().enumerate().map(|(i,r)|format!("{}. {}",i+1,r["originalText"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("\n"));
 s.meaning=json!({"act":"source-conversation-clarification","originalSource":s.source,"sourceContextContinuation":true});s.answers=json!({"status":"source-context-continuation-ambiguous","choices":recs,"originalIntentPreserved":true,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text}));s.language=language;reject(s,"source-context-continuation-selection",json!({"choices":recs}));Ok(true)
}
pub(super) fn choose(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let pending=s.discourse[PENDING].clone();if pending["schema"]!=RESUME_SCHEMA||pending["digest"].as_str()!=pin(&pending).ok().as_deref(){return Ok(false);}
 let Some(source)=pending["source"].as_str().filter(|v|registered_utterance(v))else{return Ok(false);};let Some(choices)=pending["choices"].as_array()else{return Ok(false);};
 let raw=s.text.trim();let recent=s.discourse["sourceConversationIntentGraph"].as_array().and_then(|v|v.first()).is_some_and(|r|r["originalSource"]==source);if !recent&&!raw.starts_with("option "){return Ok(false);}
 let number=raw.strip_prefix("option ").unwrap_or(raw).parse::<usize>().ok().and_then(|n|n.checked_sub(1)).or_else(||(choices.len()==1&&matches!(raw.to_ascii_lowercase().as_str(),"yes"|"oui"|"ja"|"はい")).then_some(0));let exact=choices.iter().filter(|r|r["originalText"].as_str().is_some_and(|v|normalize(v)==normalize(raw))).collect::<Vec<_>>();
 let Some(chosen)=number.and_then(|i|choices.get(i)).or_else(||if let [r]=exact.as_slice(){Some(*r)}else{None})else{return Ok(false);};
 let Some(record)=rows(s).into_iter().find(|r|r["identity"]==chosen["identity"]&&r["originalSource"]==chosen["originalSource"])else{return Ok(false);};let mut witness=pending["sourceWitness"].clone();
 if chosen["selectionWitness"]["actualNativePropositionalReferenceAlignment"].is_object(){if chosen["originalTextSha256"]!=record["originalTextSha256"]||chosen["actualOriginalIntentContractDigest"].as_str()!=digest("control.source-resume-original-intent-contract",&record["originalSourceObligationContract"]).ok().as_deref(){return Ok(false);}witness["actualNativePropositionalReferenceAlignment"]=chosen["selectionWitness"]["actualNativePropositionalReferenceAlignment"].clone();witness["actualOwnerExplicitlySelectedRetainedIntentScope"]=json!(true);}
 witness["originalContinuationSource"]=json!(source);witness["ownerSelectionSource"]=json!(s.source);witness["sourceIntentRevalidated"]=json!(true);
 s.discourse.as_object_mut().map(|o|o.remove(PENDING));replay(s,&record,&witness,grant,cancel)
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
   offer(s,witness,choices)
  }
 }
}
fn begin_mode(s:&mut Interaction,grant:&Value,cancel:&AtomicBool,document_only:bool)->Result<bool,String>{
 let live=!registered_utterance(&s.source);
 if !s.meaning.is_null()||live&&(document_only||!super::super::turn_synthesis::live_expression_source(s,&s.source)){return Ok(false);}
 if !document_only&&!live{if let Some(witness)=super::proposition_alignment::pending_witness(s){return resolve_propositional(s,witness,grant,cancel);}else{super::proposition_alignment::clear(s);}}
 let interrupted_delivery=if document_only{Value::Null}else{crate::cognition::workspace::source_speech_expression::interrupted_native_delivery_context(s)};
 // A volatile Elysium turn can resume only the already verified interrupted
 // read-only native delivery/query. No ordinary stored action or project
 // intent is activated by widening this old durable-statement guard.
 if interrupted_delivery.is_null()&&(live||rows(s).is_empty()){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if (s.text.len()as u64).saturating_mul(64)>memory/4||memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let language=if matches!(s.language.as_str(),"fr"|"de"|"ja"){s.language.clone()}else if s.language=="auto"{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())}else{"en".into()};
 let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(&language,memory)?};let model=if let Some(pack)=pack{&pack.model}else{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut dictionary=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let mut cache=ContextConceptCache::default();let Some(first)=source_reading(s,&language,model,&graph,&interrupted_delivery,&mut cache,&mut english,&mut dictionary,memory,cancel)?else{return Ok(false);};let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;
 let key=|v:&Value|json!([v["operation"],v["conditional"]["assumptions"],v["temporalReferenceScope"],super::proposition_alignment::reading_key(&v["actualPropositionalReferenceContent"]),v["sourceNominalSpans"].as_array().into_iter().flatten().filter(|r|r["genericContextReference"]!=true).map(|r|&r["sourceSpan"]).collect::<Vec<_>>()]).to_string();let mut readings=BTreeMap::from([(key(&first),first)]);
 for row in lattice["hypotheses"].as_array().into_iter().flatten(){if let Some(r)=source_reading(s,&language,model,&row["graph"],&interrupted_delivery,&mut cache,&mut english,&mut dictionary,memory,cancel)?{readings.entry(key(&r)).or_insert(r);}}
 if readings.len()!=1{return Ok(false);}let witness=readings.into_values().next().unwrap();if witness["actualPropositionalReferenceContent"].is_object(){if document_only||live{return Ok(false);}return resolve_propositional(s,witness,grant,cancel);}if !document_only&&crate::cognition::workspace::source_speech_expression::resume_interrupted_native_delivery(s,&witness,grant,cancel)?{return Ok(true);}if live{return Ok(false);}let choices=candidates(s,&witness,&mut english,&mut dictionary,cancel)?;if choices.is_empty()||document_only&&choices.iter().any(|r|r["record"]["kind"]!="document-question"){return Ok(false);}
 if witness["operation"]=="compare"&&choices.len()==2{return compare(s,&choices.iter().map(|r|r["record"].clone()).collect::<Vec<_>>(),&witness,grant,cancel);}
 if choices.len()==1&&choices[0]["sourceLexicalTopicProposals"].as_array().is_none_or(|v|v.is_empty()){return replay(s,&choices[0]["record"],&witness,grant,cancel);}
 offer(s,witness,choices)
}
pub(super) fn roots_pending(s:&Interaction)->BTreeSet<String>{let mut out=roots(&s.discourse[PENDING]);out.extend(super::proposition_alignment::roots_pending(s));out}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{let pending=&s.discourse[PENDING];if roots_pending(s).is_disjoint(removed){pending.clone()}else{Value::Null}}
