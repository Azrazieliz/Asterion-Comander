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
fn unavailable(language:&str,original:&str)->String{match language{
 "fr"=>format!("Je n’ai pas encore pu établir la réponse à cette question : « {original} »"),
 "de"=>format!("Die Antwort auf diese Frage konnte ich noch nicht belegen: „{original}“"),
 "ja"=>format!("この質問への答えはまだ確認できていません：「{original}」"),
 _=>format!("I couldn't establish the answer to this question: “{original}”")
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
fn changed_since_answer(s:&Interaction,row:&Value,later:&[Value],lang:&str,grant:&Value,cancel:&AtomicBool,budget:&mut usize)->Result<Option<(String,Value)>,String>{
 if row["answered"]!=true||later.is_empty()||*budget==0{return Ok(None);}let later_mutations=later.iter().filter(|r|matches!(r["meaning"]["act"].as_str(),Some("assert"|"rule"))&&(r["answered"]==true||r["answerReceipt"]["closureComplete"]==true)).collect::<Vec<_>>();if later_mutations.is_empty(){return Ok(None);}
 if row["answerKnowledgeRevision"].as_str()==Some(s.knowledge.revision.as_str()){return Ok(None);}let time:Option<i64>=if row.get("answerTime").is_some(){decode(&row["answerTime"],"original independent answer time")?}else{s.time};
 if let Some(query)=discourse_purpose::exact_query_descriptor(&row["meaning"],&row["answerReceipt"]){let before=discourse_purpose::canonical_question_outcome(&row["answerReceipt"]);if before.is_some(){*budget=budget.saturating_sub(1);if let Some(current)=discourse_purpose::exact_query_reassessment(s,&query,time,grant,cancel)?{if discourse_purpose::canonical_question_outcome(&current)==before{return Ok(None);}let (text,plan)=discourse_purpose::corrected_question_response(s,row["originalText"].as_str().unwrap_or(""),&query,&row["answerReceipt"],&current,lang,grant,cancel)?;
 return Ok(Some((text,json!({"exactOriginalAnswerTime":time,"actualCurrentKnowledgeRevision":s.knowledge.revision,"originalHistoricalAnswerNotCurrentClaim":true,"actualLaterMutationSourceSpans":later_mutations.iter().map(|r|&r["sourceSpan"]).collect::<Vec<_>>(),"currentIndependentProof":current,"actualCorrectedQuestionResponsePlan":plan}))));}}}
 // If the original scope cannot be safely replayed, do not invent a simpler
 // question. Mark a previously observed answer as historical only when an
 // exact earlier witness is no longer supported at the same time.
 let mut changed=vec![];let mut seen=BTreeSet::new();for witness in row["answerReceipt"]["solutions"].as_array().into_iter().flatten().flat_map(|r|r["evidence"].as_array().into_iter().flatten()){if *budget==0||seen.len()>=4{break;}let Ok(atom)=decode::<Atom>(&witness["atom"],"earlier exact answer witness")else{continue;};if !seen.insert(atom.key()){continue;}*budget=budget.saturating_sub(1);let current=s.knowledge.query(&atom,time)?;if current["closureComplete"]==true&&current["status"]!="supported"{changed.push(json!({"originalWitness":witness,"currentProof":current}));}}
 if changed.is_empty(){return Ok(None);}let text=match lang{"fr"=>"Les éléments actuels ne confirment plus une partie de la réponse précédente. Je n'ai pas encore revérifié toute la question originale.","de"=>"Die aktuellen Belege stützen einen Teil der früheren Antwort nicht mehr. Die ursprüngliche Frage ist noch nicht vollständig neu geprüft.","ja"=>"先ほどの回答の一部は現在の証拠では確認できません。元の質問全体はまだ再検証していません。",_=>"Part of that earlier answer is no longer supported by the current evidence. I haven't yet reverified the entire original question."};Ok(Some((text.to_owned(),json!({"originalHistoricalAnswerNotCurrentClaim":true,"originalWitnessRechecks":changed,"completeOriginalQuestionReevaluationEstablished":false}))))
}
pub(super) fn compose(s:&mut Interaction,rows:&[Value],grant:&Value,cancel:&AtomicBool)->Result<(String,Value),String>{
 let lang=language(s,rows);let mut units=Vec::<Utterance>::new();let mut i=0;let mut budget=8usize;let mut reassess_budget=4usize;let joint_initial=grant["work"].as_u64().unwrap_or(0);let mut joint_budget=joint_initial;let mut previous_joint_miss=None;
 while i<rows.len(){
  let row=&rows[i];
  let is_plain=plain_assertion(row);
  if let Some((end,text,evidence))=super::revision_synthesis::consecutive(s,rows,i,is_plain)?{
   let language=rows[end]["answerLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(&lang).to_owned();
   units.push(Utterance{indices:(i..=end).collect(),text,evidence,category:"native-current-revision-chain",language});i=end+1;continue;
  }
  if is_plain{
   // Contiguous acknowledgments can share one utterance without changing
   // source state. Do not elide the actual attributed statements.
   let start=i;let mut originals=vec![];
   let assertion_language=rows[i]["answerLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(&lang).to_owned();
   while i<rows.len()&&plain_assertion(&rows[i])&&rows[i]["answerLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(&lang)==assertion_language{originals.push(rows[i]["originalText"].as_str().unwrap_or("").trim());i+=1;}
   let text=if i-start==1{rows[start]["answer"].as_str().unwrap_or(originals[0]).to_owned()}else{acknowledgment(&assertion_language).to_owned()};
   units.push(Utterance{indices:(start..i).collect(),text,evidence:json!({"actualAttributedSourceStatements":originals,"notIndependentObservations":true}),category:"acknowledgment",language:assertion_language});continue;
  }
  // Every original complete answer arm is a separate proof. Reuse its
  // native surfaces and aggregate exact shared claims across contiguous
  // arms in the same language/time context, not question-text echoes.
  if joint_budget>0&&previous_joint_miss!=Some(i){
   if let Some(first)=super::proof_synthesis::arm(s,row,i,grant,cancel,&mut joint_budget)?{
    let start=i;let language=first.language.clone();let mut arms=vec![first];i+=1;
    while i<rows.len()&&joint_budget>0&&rows[i]["answerLanguage"].as_str()==Some(language.as_str()){
     match super::proof_synthesis::arm(s,&rows[i],i,grant,cancel,&mut joint_budget)?{Some(arm)=>{arms.push(arm);i+=1;},None=>{previous_joint_miss=Some(i);break;}}
    }
    let (text,evidence)=super::proof_synthesis::combine(s,arms,grant,cancel,&mut joint_budget)?;
    units.push(Utterance{indices:(start..i).collect(),text,evidence,category:"native-shared-proof-answer",language});continue;
   }
  }
  let arm_language=row["answerLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(&lang).to_owned();
  let original=row["originalText"].as_str().unwrap_or("");
  let answer=row["answer"].as_str().filter(|t|!t.trim().is_empty());
  let synthesized=if budget>0{render_independent(s,row,grant,cancel,&mut budget)?}else{None};
  let (mut text,mut evidence,category)=match (synthesized,answer){
   (Some((t,r)),_) if !t.is_empty()=>(t,r,"independent-answer"),
   (_,Some(t))=>(t.to_owned(),json!({"originalRouteReceiptDigest":digest("control.source-sequence-answer",&row["answerReceipt"]).ok(),"originalRouteTextPreserved":true}),"native-response"),
   _=>{let established=row["meaning"]["act"].as_str().is_some()&&row["actualOriginalScopeDeferred"]!=true;(if established{unavailable(&arm_language,original)}else{unresolved(&arm_language,original)},json!({"originalSourceReadingUnresolved":!established,"actualKnownQuestionAnswerUnresolved":established}),"unresolved")},
  };
  if let Some((note,rechecked))=changed_since_answer(s,row,&rows[i+1..],&arm_language,grant,cancel,&mut reassess_budget)?{text=note;evidence["subsequentCorrectionRevalidation"]=rechecked;}
  units.push(Utterance{indices:vec![i],text,evidence,category,language:arm_language});i+=1;
 }
 s.total_work=s.total_work.saturating_add(joint_initial.saturating_sub(joint_budget));
 // The independent child receipts are not the complete mixed-intent
 // response. Where native goals exist, independently verify a whole-turn
 // conditional route and actual current dependencies before synthesis.
 let mut semantic_subgoals=Value::Null;let old_language=std::mem::replace(&mut s.language,lang.clone());let synthesis=super::subgoal_synthesis::compose(s,rows,grant,cancel);s.language=old_language;
 if let Some((text,whole,indices))=synthesis?{if !text.is_empty(){units.push(Utterance{indices,text,evidence:json!({"actualSemanticSubgoalPlanDigest":digest("control.whole-turn-semantic-subgoals",&whole)?,"additionalJointInferenceVerifiedSeparately":true}),category:"whole-turn-subgoal-synthesis",language:lang.clone()});}semantic_subgoals=whole;}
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
 for u in compact{let continuation=matches!(u.category,"independent-answer"|"native-shared-proof-answer")&&previous.as_ref().is_some_and(|(cat,language)|matches!(*cat,"independent-answer"|"native-shared-proof-answer")&&language==&u.language);
  if !output.is_empty(){if continuation{if u.language!="ja"{output.push(' ');}}else{output.push_str("\n\n");paragraph+=1;}}
  let start=output.len();output.push_str(&u.text);let end=output.len();languages.insert(u.language.clone());
  speech.push(json!({"exactFinalAnswerUtf8Span":[start,end],"text":u.text,"language":u.language,"communicativeFunction":u.category,"originalClauseIndices":u.indices,"newSpeechOrActionAuthority":false}));
  plan.push(json!({"originalClauseIndices":u.indices,"communicativeFunction":u.category,"actualText":u.text,"surfaceLanguage":u.language,"sourceEvidence":u.evidence,"paragraphIndex":paragraph,"semanticJoining":false}));previous=Some((u.category,u.language));
 }
 let homogeneous=if languages.len()==1{languages.iter().next().cloned()}else{None};
 Ok((output.clone(),json!({"schema":"asterion.control.independent-dialogue-turn-realization/1","originalClauseCoverage":rows.len(),"discourseUnits":plan,"actualWholeTurnSemanticSubgoalPlan":semantic_subgoals,"allOriginalAnswerReceiptsRetained":true,"independentQuestionScopesPreserved":true,"speechPresentation":{"schema":"asterion.control.exact-native-discourse-speech-presentation/1","finalAnswerSha256":asterion_store::persistence::hash(output.as_bytes()),"exactSpeechUnits":speech,"homogeneousLanguage":homogeneous,"mixedLanguage":languages.len()>1,"sharedConversationIdentityPreserved":true,"playbackAuthorized":false},"externalEffectsAuthorized":false})))
}
