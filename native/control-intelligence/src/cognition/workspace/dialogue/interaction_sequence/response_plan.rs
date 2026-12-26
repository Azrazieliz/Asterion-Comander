//! Turn-level realization over independently evaluated speech acts.
//! Clause receipts remain immutable. A projected answer may be expanded
//! into actual witnessed propositions, but never into a join between arms.
use super::*;

struct Utterance { indices: Vec<usize>, text: String, evidence: Value, category: &'static str }
fn sentence(text:&str)->String{
 let x=text.trim(); if x.is_empty(){return String::new();}
 if x.ends_with(['.','?','!','。','？','！']) {x.to_owned()}else{format!("{x}.")}
}
fn language(s:&Interaction,rows:&[Value])->String{
 if s.language!="auto"{return s.language.clone();}
 let known=rows.iter().filter_map(|r|r["answerLanguage"].as_str()).filter(|x|*x!="auto").collect::<BTreeSet<_>>();
 if known.len()==1{known.into_iter().next().unwrap_or("en").into()}else{"en".into()}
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
fn render_independent(s:&Interaction,row:&Value,grant:&Value,cancel:&AtomicBool,budget:&mut usize)->Result<Option<(String,Value)>,String>{
 let Some(claims)=independent_claims(row)else{return Ok(None);};
 if claims.len()>*budget||claims.len()>4{return Ok(None);}
 let mut local=s.clone();if let Some(language)=row["answerLanguage"].as_str().filter(|x|*x!="auto"){local.language=language.into();}
 let mut rendered=vec![]; let mut texts=vec![];
 for claim in claims{
  if cancel.load(Ordering::Acquire){return Ok(None);}
  let a=decode::<Atom>(&claim["atom"],"speech act proposition")?;
  // Final context may reflect a subsequent correction. Rephrase only
  // where the originally witnessed proposition is still supported; the
  // original route's answer remains intact otherwise.
  if !s.knowledge.query(&a,s.time).ok().is_some_and(|v|v["status"]=="supported"){return Ok(None);}
  *budget=budget.saturating_sub(1);
  let realization=if local.language=="en"{surface_graph::realize_atom(&local,&a,grant,cancel)?}else{surface_graph::realize_multilingual(&local,&a,grant,cancel)?};
  let Some(replay)=realization else{return Ok(None);};
  let Some(text)=replay["text"].as_str().filter(|v|!v.trim().is_empty())else{return Ok(None);};
  texts.push(sentence(text));rendered.push(json!({"claim":claim,"nativeRealization":replay}));
 }
 Ok(Some((texts.join(if local.language=="ja"{""}else{" "}),json!({"originalIndependentQuestion":row["meaning"],"propositions":rendered,"allWitnessedBindingsRendered":true,"otherArmsNotJoined":true}))))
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
pub(super) fn compose(s:&Interaction,rows:&[Value],grant:&Value,cancel:&AtomicBool)->Result<(String,Value),String>{
 let lang=language(s,rows);let mut units=Vec::<Utterance>::new();let mut i=0;let mut budget=8usize;
 while i<rows.len(){
  let row=&rows[i];
  if plain_assertion(row){
   // Contiguous acknowledgments can share one utterance without changing
   // source state. Do not elide the actual attributed statements.
   let start=i;let mut originals=vec![];
   while i<rows.len()&&plain_assertion(&rows[i]){originals.push(rows[i]["originalText"].as_str().unwrap_or("").trim());i+=1;}
   let text=if i-start==1{rows[start]["answer"].as_str().unwrap_or(originals[0]).to_owned()}else{format!("{} {}",acknowledgment(&lang),originals.iter().map(|x|sentence(x)).collect::<Vec<_>>().join(" "))};
   units.push(Utterance{indices:(start..i).collect(),text,evidence:json!({"actualAttributedSourceStatements":originals,"notIndependentObservations":true}),category:"acknowledgment"});continue;
  }
  let original=row["originalText"].as_str().unwrap_or("");
  let answer=row["answer"].as_str().filter(|t|!t.trim().is_empty());
  let synthesized=if budget>0{render_independent(s,row,grant,cancel,&mut budget)?}else{None};
  let (mut text,mut evidence,category)=match (synthesized,answer){
   (Some((t,r)),_) if !t.is_empty()=>(t,r,"independent-answer"),
   (_,Some(t))=>(t.to_owned(),json!({"originalRouteReceiptDigest":digest("control.source-sequence-answer",&row["answerReceipt"]).ok(),"originalRouteTextPreserved":true}),"native-response"),
   _=>(unresolved(&lang,original),json!({"originalSourceReadingUnresolved":true}),"unresolved"),
  };
  if let Some((note,rechecked))=changed_since_answer(s,row,&rows[i+1..],&lang)?{text.push_str(" ");text.push_str(&note);evidence["subsequentCorrectionRevalidation"]=rechecked;}
  units.push(Utterance{indices:vec![i],text,evidence,category});i+=1;
 }
 // Only grammar-complete independently replayed clauses are connected
 // into one paragraph. Original explanations, corrections and ambiguity
 // retain their own paragraph and semantic boundary.
 let mut paragraphs=Vec::<String>::new();let mut plan=vec![];let mut prior="";
 for u in units{
  let continuation=u.category=="independent-answer"&&prior=="independent-answer";
  if continuation{if let Some(last)=paragraphs.last_mut(){if lang!="ja"{last.push(' ');}last.push_str(&u.text);}}else{paragraphs.push(u.text.clone());}
  plan.push(json!({"originalClauseIndices":u.indices,"communicativeFunction":u.category,"actualText":u.text,"sourceEvidence":u.evidence,"paragraphIndex":paragraphs.len()-1,"semanticJoining":false}));prior=u.category;
 }
 Ok((paragraphs.join("\n\n"),json!({"schema":"asterion.control.independent-dialogue-turn-realization/1","originalClauseCoverage":rows.len(),"discourseUnits":plan,"allOriginalAnswerReceiptsRetained":true,"independentQuestionScopesPreserved":true,"externalEffectsAuthorized":false})))
}
