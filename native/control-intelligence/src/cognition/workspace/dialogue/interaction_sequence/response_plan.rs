//! Turn-level realization over independently evaluated speech acts.
//! Clause receipts remain immutable. A projected answer may be expanded
//! into actual witnessed propositions, but never into a join between arms.
use super::*;

struct Utterance { indices: Vec<usize>, text: String, evidence: Value, category: &'static str, language:String }
fn sentence(text:&str)->String{
 let x=text.trim(); if x.is_empty(){return String::new();}
 if x.ends_with(['.','?','!','。','？','！']) {x.to_owned()}else{format!("{x}.")}
}
fn language(s:&Interaction,rows:&[Value])->String{
 if s.language!="auto"{return s.language.clone();}
 let known=rows.iter().filter_map(|r|r["answerLanguage"].as_str()).filter(|x|*x!="auto").collect::<BTreeSet<_>>();
 if known.len()==1{known.into_iter().next().unwrap_or("en").into()}else{rows.iter().rev().filter_map(|r|r["answerLanguage"].as_str()).find(|x|*x!="auto").unwrap_or("en").into()}
}
fn acknowledgment(language:&str)->&'static str{match language{"fr"=>"J'ai bien noté ces informations.","de"=>"Ich habe diese Angaben verstanden.","ja"=>"以上の内容を把握しました。",_=>"I've noted that."}}
fn unresolved(language:&str,original:&str)->String{match language{
 "fr"=>format!("Je n'ai pas encore compris cette partie avec suffisamment de certitude : « {original} »"),
 "de"=>format!("Diesen Teil habe ich noch nicht eindeutig verstanden: „{original}“"),
 "ja"=>format!("この部分の意味はまだ確定できていません：「{original}」"),
 _=>format!("I'm not sure I've understood this part: “{original}”")
}}
fn plain_assertion(row:&Value)->bool{
 if row["answered"]!=true||row["meaning"]["act"]!="assert"||row["answerReceipt"]["status"]!="supported"||row["answerReceipt"]["closureComplete"]!=true||!row["answerReceipt"]["conflicts"].as_array().is_some_and(Vec::is_empty){return false;}
 // Do not swallow corrections, explanations, or additional goal outcomes in
 // a generic acknowledgment. Admit any ordinary source-proven assertion,
 // regardless of the grammatical route or the language of its generated text.
 let m=&row["meaning"];let a=&row["answerReceipt"];
 if ["purposeExplanation","revisionProposal","crossContextCorrection","historicalOwnerCorrection","eventCorrection","supersedesFact","supersedesFacts"].iter().any(|k|!m[*k].is_null())||["sourceRevisionConversationRecord","semanticTaskContinuityUpdates","goalAgendaUpdates","generalHypothesisObservationUpdates"].iter().any(|k|!a[*k].is_null()){return false;}
 if a["sourceConversationalTurnPlan"]["communicationMoves"].as_array().is_some_and(|moves|moves.len()>1){return false;}
 let claims=atoms(m).unwrap_or_default();!claims.is_empty()&&claims.iter().all(|atom|atom.validate(true).is_ok()&&a["solutions"].as_array().into_iter().flatten().flat_map(|r|r["evidence"].as_array().into_iter().flatten()).any(|w|w["atom"]==json!(atom)))&&row["originalText"].as_str().is_some_and(|x|!x.trim().is_empty())
}
fn independent_claims(row:&Value)->Option<Vec<Value>>{
 let m=&row["meaning"];let answer=&row["answerReceipt"];
 if row["answered"]!=true||m["act"]!="query"||m["explain"]==true||m["purposeExplanation"].is_object()
 ||m["openEventFrame"]["retrieveAttributedEvent"]==true||m["relativeConjunction"]==true
 ||answer["closureComplete"]!=true||answer["status"]!="supported"
 ||!answer["conflicts"].as_array().is_some_and(Vec::is_empty){return None;}
 let q=atoms(m).ok()?; if q.len()!=1||q[0].predicate.starts_with("event_")||q[0].arguments.len()>2{return None;}
 let vars=q[0].arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>();
 if vars.len()!=1{return None;}
 let mut claims=BTreeMap::new();let solutions=answer["solutions"].as_array()?;
 if solutions.is_empty()||solutions.len()>12{return None;}
 for solution in solutions{
  let b=decode::<Bindings>(&solution["bindings"],"independent sequence answer binding").ok()?;
  let a=semantic::substitute_atom(&q[0],&b).ok()?; if a.validate(true).is_err(){return None;}
  let exact=solution["evidence"].as_array()?.iter().filter(|e|decode::<Atom>(&e["atom"],"independent sequence answer evidence").ok().as_ref()==Some(&a)).cloned().collect::<Vec<_>>();
  if exact.is_empty(){return None;}
  claims.entry(a.key()).or_insert_with(||json!({"atom":a,"originalAnswerBinding":b,"exactNativeWitnesses":exact}));
 }
 if claims.is_empty(){None}else{Some(claims.into_values().collect())}
}
fn render_independent(s:&mut Interaction,row:&Value,grant:&Value,cancel:&AtomicBool,budget:&mut usize)->Result<Option<(String,Value)>,String>{
 let Some(claims)=independent_claims(row)else{return Ok(None);};
 if claims.len()>*budget||claims.len()>4{return Ok(None);}
 let language=row["answerLanguage"].as_str().filter(|x|*x!="auto").unwrap_or(&s.language).to_owned();let old_language=std::mem::replace(&mut s.language,language);
 let outcome=(||{let mut rendered=vec![]; let mut texts=vec![];
 for claim in claims{
  if cancel.load(Ordering::Acquire){return Ok(None);}
  let a=decode::<Atom>(&claim["atom"],"speech act proposition")?;
  // Final context may reflect a subsequent correction. Rephrase only
  // where the originally witnessed proposition is still supported; the
  // original route's answer remains intact otherwise.
  if !s.knowledge.query(&a,s.time).ok().is_some_and(|v|v["status"]=="supported"){return Ok(None);}
  *budget=budget.saturating_sub(1);
  let realization=if s.language=="en"{surface_graph::realize_atom(s,&a,grant,cancel)?}else{surface_graph::realize_multilingual(s,&a,grant,cancel)?};
  let Some(replay)=realization else{return Ok(None);};
  let Some(text)=replay["text"].as_str().filter(|v|!v.trim().is_empty())else{return Ok(None);};
  texts.push(sentence(text));rendered.push(json!({"claim":claim,"nativeRealization":replay}));
 }
 Ok(Some((texts.join(if s.language=="ja"{""}else{" "}),json!({"originalIndependentQuestion":row["meaning"],"propositions":rendered,"allWitnessedBindingsRendered":true,"otherArmsNotJoined":true}))))})();s.language=old_language;outcome
}
fn changed_since_answer(s:&Interaction,row:&Value,later:&[Value],lang:&str)->Result<Option<(String,Value)>,String>{
 if row["answered"]!=true||row["meaning"]["act"]!="query"||row["answerReceipt"]["status"]!="supported"||!s.knowledge.complete()||later.is_empty(){return Ok(None);}
 let later_revisions=later.iter().filter(|r|r["meaning"]["act"]=="assert"&&r["answered"]==true&&(r["meaning"]["supersedesFact"].is_string()||r["meaning"]["supersedesFacts"].is_array()||r["meaning"]["crossContextCorrection"].is_object()||r["meaning"]["eventCorrection"].is_object()||r["meaning"]["historicalOwnerCorrection"].is_object())).collect::<Vec<_>>();if later_revisions.is_empty(){return Ok(None);}
 let mut changed=vec![];let mut seen=BTreeSet::new();for witness in row["answerReceipt"]["solutions"].as_array().into_iter().flatten().flat_map(|r|r["evidence"].as_array().into_iter().flatten()){let Ok(atom)=decode::<Atom>(&witness["atom"],"prior clause independently witnessed proposition")else{continue;};if !seen.insert(atom.key()){continue;}let current=s.knowledge.query(&atom,s.time)?;if current["status"]!="supported"{changed.push(json!({"earlierWitness":witness,"earlierAtom":atom,"currentProof":current}));}}
 if changed.is_empty(){return Ok(None);}
 // Re-answer an ordinary single-role question where the complete current
 // proof supports a new answer. Do not lose typed restrictions, exclusions,
 // conditional scope or a joined query when recomputing a projection.
 let mut updated=Value::Null;let mut current_text=None;let meaning=&row["meaning"];
 let scope_safe=meaning.as_object().is_some_and(|m|m.keys().all(|k|matches!(k.as_str(),"act"|"atoms"|"composition"|"neuralCandidates"|"sourceRoleParticipants"|"openOriginalText"|"openQuestionRole"|"openQuestion"|"originalSource")));
 if scope_safe{let qs=atoms(meaning).unwrap_or_default();if let [q]=qs.as_slice(){let vars=q.arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>();if vars.len()==1{let name=vars.first().unwrap();let proof=s.knowledge.query(q,s.time)?;if proof["closureComplete"]==true{let mut supported=BTreeMap::<String,Value>::new();let mut conflicting=vec![];
  for w in proof["positive"].as_array().into_iter().flatten(){let Some(v)=w["bindings"].get(name)else{continue;};let Ok(a)=decode::<Atom>(&w["atom"],"current corrected question proposition")else{continue;};let current=s.knowledge.query(&a,s.time)?;if current["status"]=="supported"{supported.entry(v.to_string()).or_insert(v.clone());}else{conflicting.push(w.clone());}}
  if !supported.is_empty()&&conflicting.is_empty(){let values=supported.values().map(|v|v.as_str().map(|text|scoped_subject_label(s,text)).unwrap_or_else(||v.to_string())).collect::<Vec<_>>();let list=values.join(if lang=="ja"{"、"}else{", "});current_text=Some(match lang{"fr"=>format!("Après votre correction, la réponse établie est : {list}."),"de"=>format!("Nach deiner Korrektur lautet die belegte Antwort: {list}."),"ja"=>format!("訂正後に確認できる回答は、{list}です。"),_=>format!("After your correction, the supported answer is: {list}.")});updated=json!({"exactOriginalQuery":q,"currentProof":proof,"currentSupportedBindings":supported.into_values().collect::<Vec<_>>(),"unresolvedBindings":conflicting});}
 }}}}
 let clarification=match lang{"fr"=>"Cette réponse correspondait à l’état des informations avant la correction suivante ; les éléments actuels ne l’établissent plus de la même façon.","de"=>"Diese Antwort entsprach dem Stand vor der folgenden Korrektur; die aktuellen Belege stützen sie nicht mehr in derselben Weise.","ja"=>"この回答は後の訂正前の情報に基づいており、現在の根拠では同じようには確定できません。",_=>"That answer reflected what was established before your later correction. The current evidence no longer supports it in the same way."};let clarification=if let Some(current)=current_text{format!("{clarification} {current}")}else{clarification.into()};Ok(Some((clarification,json!({"currentRecomputedAnswer":updated,"originalEarlierProofsRechecked":changed,"laterCorrectionSourceSpans":later_revisions.iter().map(|r|r["sourceSpan"].clone()).collect::<Vec<_>>(),"originalHistoricalAnswerNotCurrentClaim":true}))))
}
pub(super) fn compose(s:&mut Interaction,rows:&[Value],grant:&Value,cancel:&AtomicBool)->Result<(String,Value),String>{
 let lang=language(s,rows);let mut units=Vec::<Utterance>::new();let mut i=0;let mut budget=8usize;
 while i<rows.len(){
  let row=&rows[i];
  if plain_assertion(row){
   // Contiguous acknowledgments can share one utterance without changing
   // source state. Do not elide the actual attributed statements.
   let start=i;let mut originals=vec![];
   let assertion_language=rows[i]["answerLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(&lang).to_owned();
   while i<rows.len()&&plain_assertion(&rows[i])&&rows[i]["answerLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(&lang)==assertion_language{originals.push(rows[i]["originalText"].as_str().unwrap_or("").trim());i+=1;}
   let text=if i-start==1{rows[start]["answer"].as_str().unwrap_or(originals[0]).to_owned()}else{acknowledgment(&assertion_language).to_owned()};
   units.push(Utterance{indices:(start..i).collect(),text,evidence:json!({"actualAttributedSourceStatements":originals,"notIndependentObservations":true}),category:"acknowledgment",language:assertion_language});continue;
  }
  let arm_language=row["answerLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(&lang).to_owned();
  let original=row["originalText"].as_str().unwrap_or("");
  let answer=row["answer"].as_str().filter(|t|!t.trim().is_empty());
  let synthesized=if budget>0{render_independent(s,row,grant,cancel,&mut budget)?}else{None};
  let (mut text,mut evidence,category)=match (synthesized,answer){
   (Some((t,r)),_) if !t.is_empty()=>(t,r,"independent-answer"),
   (_,Some(t))=>(t.to_owned(),json!({"originalRouteReceiptDigest":digest("control.source-sequence-answer",&row["answerReceipt"]).ok(),"originalRouteTextPreserved":true}),"native-response"),
   _=>(unresolved(&arm_language,original),json!({"originalSourceReadingUnresolved":true}),"unresolved"),
  };
  if let Some((note,rechecked))=changed_since_answer(s,row,&rows[i+1..],&arm_language)?{text=note;evidence["subsequentCorrectionRevalidation"]=rechecked;}
  units.push(Utterance{indices:vec![i],text,evidence,category,language:arm_language});i+=1;
 }
 // Only grammar-complete independently replayed clauses are connected
 // into one paragraph. Original explanations, corrections and ambiguity
 // retain their own paragraph and semantic boundary.
 // Native source replay already yielded complete independent clauses.
 // Compose only adjacent singleton semantic answers with a source-backed
 // common participant, identical output language and no later revisions.
 let mut compact=Vec::<Utterance>::new();
 for next in units{let paired=if let Some(prior)=compact.last_mut(){if prior.category=="independent-answer"&&next.category=="independent-answer"&&prior.language=="en"&&next.language=="en"&&prior.indices.len()==1&&!prior.evidence["subsequentCorrectionRevalidation"].is_object()&&!next.evidence["subsequentCorrectionRevalidation"].is_object(){
  let left=prior.evidence["propositions"].as_array();let right=next.evidence["propositions"].as_array();
  if let (Some(l),Some(r))=(left,right){if let ([a],[b])=(l.as_slice(),r.as_slice()){if let Some(surface)=surface_graph::coordinate_independent(s,a,b,grant,cancel)?{
   prior.text=surface["text"].as_str().unwrap_or(&prior.text).to_owned();prior.indices.extend(next.indices.iter().copied());prior.evidence=json!({"independentSurfaceCoordination":surface,"originalIndependentReceipts":[prior.evidence,next.evidence],"semanticJoining":false});true
  }else{false}}else{false}}else{false}
 }else{false}}else{false};if !paired{compact.push(next);}}
 let mut output=String::new();let mut plan=vec![];let mut speech=vec![];let mut paragraph=0usize;let mut previous:Option<(&str,String)>=None;
 let mut languages=BTreeSet::new();
 for u in compact{let continuation=u.category=="independent-answer"&&previous.as_ref().is_some_and(|(cat,language)|*cat=="independent-answer"&&language==&u.language);
  if !output.is_empty(){if continuation{if u.language!="ja"{output.push(' ');}}else{output.push_str("\n\n");paragraph+=1;}}
  let start=output.len();output.push_str(&u.text);let end=output.len();languages.insert(u.language.clone());
  speech.push(json!({"exactFinalAnswerUtf8Span":[start,end],"text":u.text,"language":u.language,"communicativeFunction":u.category,"originalClauseIndices":u.indices,"newSpeechOrActionAuthority":false}));
  plan.push(json!({"originalClauseIndices":u.indices,"communicativeFunction":u.category,"actualText":u.text,"surfaceLanguage":u.language,"sourceEvidence":u.evidence,"paragraphIndex":paragraph,"semanticJoining":false}));previous=Some((u.category,u.language));
 }
 let homogeneous=if languages.len()==1{languages.iter().next().cloned()}else{None};
 Ok((output.clone(),json!({"schema":"asterion.control.independent-dialogue-turn-realization/1","originalClauseCoverage":rows.len(),"discourseUnits":plan,"allOriginalAnswerReceiptsRetained":true,"independentQuestionScopesPreserved":true,"speechPresentation":{"schema":"asterion.control.exact-native-discourse-speech-presentation/1","finalAnswerSha256":asterion_store::persistence::hash(output.as_bytes()),"exactSpeechUnits":speech,"homogeneousLanguage":homogeneous,"mixedLanguage":languages.len()>1,"sharedConversationIdentityPreserved":true,"playbackAuthorized":false},"externalEffectsAuthorized":false})))
}
