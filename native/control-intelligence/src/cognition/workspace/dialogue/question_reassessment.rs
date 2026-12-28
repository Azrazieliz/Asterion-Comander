//! A common exact native question scope and proof-to-response representation.
//! No original typed, relative, hypothetical or conditional restriction can
//! silently disappear by reducing a complex question to its atoms.
use super::*;
fn metadata(k:&str)->bool{matches!(k,"act"|"atoms"|"composition"|"neuralCandidates"|"excludedBinding"|"sourceRoleParticipants"|"openSourceAdmission"|"sourceMultiwordPredicateWitness"|"sourceOwnerLexicalEvidence"|"sourceLanguageIdentification"|"originalSource"|"originalUtteranceSource"|"openOriginalText"|"openQuestionRole"|"openQuestion"|"sourceObligationContract"|"conversationIntent"|"explain"|"sourceCurrentTemporalScope"|"sourceAdditiveScope"|"independentCoordinatedQuestionArm"|"coordination"|"sourceClauseEvidence"|"sourceReferenceResolution"|"foreignRoleShape"|"sourceLanguage"|"requestedResponseLanguage"|"questionProjection"|"exactNativeQueryScopeVerified"|"originalQuestionProjection"|"clarifiedBy"|"actualPragmaticQuestionRevision"|"actualPragmaticQuestionContinuation"|"actualOriginalCompoundClauseScope")}
pub(super) fn descriptor(meaning:&Value,answer:&Value)->Option<Value>{
 if meaning["act"]=="source-typed-role-query"{
  if answer["status"]!="source-typed-role-query"||answer["closureComplete"]!=true||answer["absenceIsFalse"]!=false||answer["typeConstraintNotDiscarded"]!=true||answer["worldFactsAsserted"]!=false||answer["externalEffectsAuthorized"]!=false{return None;}
  let original=meaning["actualIndependentTypedMeaningAlternatives"].as_array()?.clone();let rows=answer["actualAllIndependentTypedReadings"].as_array()?;if original.is_empty()||rows.len()!=original.len(){return None;}let mut dependencies=vec![];
  for(m,row)in original.iter().zip(rows){if row["originalMeaning"]!=*m||row["sameVariableBindingAcrossAllConstraints"]!=true||row["absenceIsFalse"]!=false{return None;}let atoms=decode::<Vec<Atom>>(&m["atoms"],"original typed question atoms").ok()?;let constraints=if let Some(v)=m["sourceTypedAnswerConstraints"].as_array(){v.clone()}else if m["sourceTypedAnswerConstraint"].is_object(){vec![m["sourceTypedAnswerConstraint"].clone()]}else{return None;};if constraints.is_empty()||atoms.is_empty()||atoms.iter().any(|a|a.validate(false).is_err())||row["originalTypedRoleConstraints"]!=json!(constraints){return None;}let evaluated=row["actualJoinedRelationProof"]["conjuncts"].as_array()?.iter().map(|r|decode::<Atom>(&r["query"],"typed evaluated original query").ok()).collect::<Option<Vec<_>>>()?;if evaluated!=atoms||row["actualJoinedRelationProof"]["closureComplete"]!=true{return None;}for atom in atoms{if !dependencies.contains(&atom){dependencies.push(atom);}}}
  let class=Atom{predicate:"be".into(),arguments:vec![json!({"var":"entity"}),json!({"var":"class"})],negative:false};if !dependencies.contains(&class){dependencies.push(class);}
  return Some(json!({"act":"source-typed-role-query","atoms":dependencies,"actualOriginalTypedMeaningAlternatives":original,"exactTypedNativeQueryScopeVerified":true,"exactNativeQueryScopeVerified":false,"actualOriginalTypedRestrictionsNotFlattened":true}));
 }

 let act=meaning["act"].as_str()?;let p=projection(act)?;if meaning["actualPragmaticQuestionRevision"].is_object()&&(meaning["actualPragmaticQuestionRevision"]["actualPriorInquiryIntentRevised"]!=true||meaning["actualPragmaticQuestionRevision"]["worldFactsAsserted"]!=false||meaning["actualPragmaticQuestionRevision"]["revisedNativeQuery"]["atoms"]!=meaning["atoms"]){return None;}if meaning["actualPragmaticQuestionContinuation"].is_object()&&(meaning["actualPragmaticQuestionContinuation"]["actualOriginalInquiryNotSuperseded"]!=true||meaning["actualPragmaticQuestionContinuation"]["worldFactsAsserted"]!=false||meaning["actualPragmaticQuestionContinuation"]["actualContinuedNativeQuery"]["atoms"]!=meaning["atoms"]){return None;}if meaning.as_object()?.keys().any(|k|!metadata(k))||answer["closureComplete"]!=true||answer["absenceIsFalse"]!=false||answer["reviewedSourceQuery"].is_object()||answer["conditionalSolutions"].is_array(){return None;}
 let atoms=decode::<Vec<Atom>>(&meaning["atoms"],"exact original question scope").ok()?;if atoms.is_empty()||atoms.iter().any(|a|a.validate(false).is_err()){return None;}
 let summaries=if p==Projection::GroundedAlternatives{answer["alternatives"].as_array()?}else{answer["conjuncts"].as_array()?};let evaluated=summaries.iter().map(|r|decode::<Atom>(&r["query"],"evaluated original query atom").ok()).collect::<Option<Vec<_>>>()?;if evaluated!=atoms{return None;}
 let excluded=meaning.get("excludedBinding").filter(|v|!v.is_null());query::validate_exclusion(&atoms,excluded).ok()?;if p==Projection::GroundedAlternatives&&answer["queryOperator"]!="or"{return None;}if p==Projection::DistinctCount&&!answer["aggregate"].is_null()&&answer["aggregate"]["operation"]!="count-distinct-bindings"{return None;}
 Some(json!({"act":act,"atoms":atoms,"excludedBinding":excluded,"exactNativeQueryScopeVerified":true,"originalQuestionProjection":meaning["questionProjection"]}))
}
pub(super) fn evaluate(s:&Interaction,q:&Value,time:Option<i64>,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if q["exactNativeQueryScopeVerified"]!=true{return Ok(None);}let Some(p)=q["act"].as_str().and_then(projection)else{return Ok(None);};let atoms=decode::<Vec<Atom>>(&q["atoms"],"exact retained question scope")?;if !s.knowledge.query_complete(&atoms){return Ok(None);}let mut local=grant.clone();local["work"]=json!(grant["work"].as_u64().unwrap_or(0));if local["work"].as_u64().unwrap_or(0)<16{return Ok(None);}let excluded=q.get("excludedBinding").filter(|v|!v.is_null());let result=match query::execute(&s.knowledge,&atoms,time,None,&local,p,excluded,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 if result["complete"]!=true||result["answer"]["closureComplete"]!=true{return Ok(None);}Ok(Some(result["answer"].clone()))
}
fn labels(s:&Interaction,values:&[Value])->Vec<String>{values.iter().filter_map(Value::as_object).filter(|m|!m.is_empty()).map(|m|m.iter().map(|(k,v)|{let value=v.as_str().map(|x|scoped_subject_label(s,x)).unwrap_or_else(||v.to_string());if m.len()==1{value}else{format!("{k}: {value}")}}).collect::<Vec<_>>().join(", ")).collect()}
fn status_text(lang:&str,status:&str)->&'static str{match (lang,status){("fr","supported")=>"Les éléments actuels le confirment.",("fr","refuted")=>"Les éléments actuels le contredisent explicitement.",("fr","inconsistent")=>"Les éléments actuels se contredisent.",("fr",_)=>"Les éléments actuels ne permettent pas de conclure.",("de","supported")=>"Die aktuellen Belege stützen die Aussage.",("de","refuted")=>"Die aktuellen Belege widersprechen der Aussage ausdrücklich.",("de","inconsistent")=>"Die aktuellen Belege widersprechen einander.",("de",_)=>"Die aktuellen Belege lassen keine Schlussfolgerung zu.",("ja","supported")=>"現在の証拠はこれを支持しています。",("ja","refuted")=>"現在の証拠は明確に反証しています。",("ja","inconsistent")=>"現在の証拠には矛盾があります。",("ja",_)=>"現在の証拠では結論は確定していません。",(_,"supported")=>"The current evidence supports it.",(_,"refuted")=>"The current evidence explicitly contradicts it.",(_,"inconsistent")=>"The current evidence conflicts.",_=>"The current evidence does not establish a conclusion."}}
fn punct(text:&str,lang:&str)->String{let t=text.trim();if t.ends_with(['.','!','?','。','！','？']){t.into()}else{format!("{t}{}",if lang=="ja"{"。"}else{"."})}}
/// Ground every binding within its original exact query group. Current
/// native proof, polarity and complete scope are necessary; the generated
/// response never uses a detached value list as its semantic basis.
fn realized_current_groups(s:&Interaction,q:&Value,current:&Value,lang:&str,grant:&Value,c:&AtomicBool)->Result<Option<(String,Vec<Value>)>,String>{
 if s.language!=lang||q["act"]!="query"||current["status"]!="supported"||current["closureComplete"]!=true||current["conflicts"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}
 let queries=decode::<Vec<Atom>>(&q["atoms"],"original rechecked scope")?;let Some(solutions)=current["solutions"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};
 let mut available=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut extent=0u64;let mut records=vec![];let mut sections=vec![];
 let mut surface_cache=BTreeMap::<String,Value>::new();
 for solution in solutions{
  let binding=decode::<Bindings>(&solution["bindings"],"rechecked original binding")?;let mut units=vec![];let mut sentences=vec![];
  for atom in &queries{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: current original answer realization".into());}
   let ground=semantic::substitute_atom(atom,&binding)?;if ground.validate(true).is_err(){return Ok(None);}let key=ground.key();
   let exact=solution["evidence"].as_array().into_iter().flatten().filter(|w|w["atom"]==json!(ground)&&w["supportsRequestedPolarity"]==true).collect::<Vec<_>>();if exact.is_empty(){return Ok(None);}
   if !surface_cache.contains_key(&key){if available<16{return Ok(None);}available-=16;let rendered=if lang=="en"{surface_graph::realize_atom(s,&ground,grant,c)}else{surface_graph::realize_multilingual(s,&ground,grant,c)};let row=match rendered{Ok(Some(v))=>v,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(8));if extent>memory/4{return Ok(None);}surface_cache.insert(key.clone(),row);}
   let surface=&surface_cache[&key];let Some(text)=surface["text"].as_str().filter(|v|!v.trim().is_empty())else{return Ok(None);};sentences.push(punct(text,lang));units.push(json!({"actualGroundedQueryAtom":ground,"actualCurrentProofWitnesses":exact,"actualNativeSurfaceIdentity":digest("control.current-question-native-surface",surface)?}));
  }
  sections.push(sentences.join(if lang=="ja"{""}else{" "}));records.push(json!({"actualOriginalBinding":binding,"actualCurrentQualifiedPropositions":units}));
 }
 let text=sections.join(if sections.len()>1{"\n"}else{""});records.push(json!({"actualNativeRealizationCache":surface_cache,"actualAllIndependentOriginalBindingGroupsCommunicated":true,"actualNoCrossBindingJoin":true}));
 Ok(Some((text,records)))
}
pub(super) fn render(s:&Interaction,original:&str,q:&Value,before:&Value,current:&Value,lang:&str,grant:&Value,c:&AtomicBool)->Result<(String,Value),String>{
 let old=if before["closureComplete"]==true{outcome(before).unwrap_or_default()}else{before.clone()};let now=outcome(current).unwrap_or_default();let old_values=old["supportedBindings"].as_array().cloned().unwrap_or_default();let new_values=now["supportedBindings"].as_array().cloned().unwrap_or_default();let added=new_values.iter().filter(|v|!old_values.contains(v)).cloned().collect::<Vec<_>>();let removed=old_values.iter().filter(|v|!new_values.contains(v)).cloned().collect::<Vec<_>>();
 let status=now["status"].as_str().unwrap_or("unknown");let mut surfaces=vec![];
 let mut text=if let Some((body,realized))=realized_current_groups(s,q,current,lang,grant,c)?{
  surfaces=realized;
  match lang{"fr"=>format!("Avec les nouvelles informations : {body}"),"de"=>format!("Mit den neuen Angaben: {body}"),"ja"=>format!("新しい情報を踏まえると、{body}"),_=>format!("With the new information: {body}")}
 }else{
  let mut result=match lang{"fr"=>format!("Pour votre question précédente (« {original} ») :"),"de"=>format!("Zu deiner früheren Frage („{original}“):"),"ja"=>format!("先ほどの質問「{original}」について："),_=>format!("For your earlier question, “{original}”:")};result.push(' ');result.push_str(status_text(lang,status));
  let values=labels(s,&new_values).join("; ");if !values.is_empty(){result.push_str(&match lang{"fr"=>format!(" Résultats actuellement étayés : {values}."),"de"=>format!("Aktuell belegte Werte: {values}."),"ja"=>format!("現在確認できる値：{values}。"),_=>format!(" Current supported values: {values}.")});}result
 };
 let values=labels(s,&removed).join("; ");if !values.is_empty(){text.push_str(&match lang{"fr"=>format!(" Ces valeurs ne sont plus étayées : {values}."),"de"=>format!("Diese Werte sind nicht mehr belegt: {values}."),"ja"=>format!("次の値は現在の証拠では確認できません：{values}。"),_=>format!(" No longer supported: {values}.")});}
 if let Some(n)=now["aggregate"]["count"].as_u64(){text.push_str(&match lang{"fr"=>format!(" {n} correspondances vérifiées."),"de"=>format!(" {n} belegte Übereinstimmungen."),"ja"=>format!("確認済みの一致は{n}件です。"),_=>format!(" {n} verified matches.")});}
 // The separate original alternatives retain their own epistemic states.
 // Where exact native grammar cannot realize them, preserve the original
 // proof and communicate that some alternatives remain unresolved.
 if q["act"]=="alternative-query"{
  let alternatives=current["alternatives"].as_array().cloned().unwrap_or_default();let mut remaining=grant["work"].as_u64().unwrap_or(0);let mut unresolved=0usize;
  for r in alternatives{let state=r["status"].as_str().unwrap_or("unknown");if !matches!(state,"supported"|"refuted"){unresolved+=1;continue;}let a=decode::<Atom>(&r["query"],"exact grounded alternative")?;let a=if state=="refuted"{a.opposite()}else{a};if a.validate(true).is_err()||s.language!=lang||remaining<16{unresolved+=1;continue;}remaining-=16;
   let rendered=if lang=="en"{surface_graph::realize_atom(s,&a,grant,c)}else{surface_graph::realize_multilingual(s,&a,grant,c)};match rendered{Ok(Some(row))=>{if let Some(t)=row["text"].as_str(){if lang!="ja"{text.push(' ');}text.push_str(&punct(t,lang));surfaces.push(row);}else{unresolved+=1;}},Ok(None)=>{unresolved+=1;},Err(e)if e.starts_with("E_RESOURCE")=>{unresolved+=1;},Err(e)=>return Err(e)}
  }
  if unresolved>0{text.push_str(match lang{"fr"=>" Les autres possibilités restent non conclues dans cette réponse.","de"=>"Die übrigen Möglichkeiten sind in dieser Antwort nicht abschließend geklärt.","ja"=>"残りの選択肢については、この回答では結論が確定していません。",_=>" The remaining alternatives are not established in this answer."});}
 }
 Ok((text,json!({"exactOriginalQuestion":q,"priorCanonicalOutcome":old,"currentCanonicalOutcome":now,"newlySupportedBindings":added,"noLongerSupportedBindings":removed,"actualIndependentRealizedPropositions":surfaces,"absenceNotFalse":true,"externalEffectsAuthorized":false})))
}
