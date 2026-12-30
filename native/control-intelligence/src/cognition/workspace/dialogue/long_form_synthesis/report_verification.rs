//! Reopen the current exact native report source, proof witnesses and
//! delivered source sections. Useful source evidence and objective
//! fulfillment remain separate: no report status or generated prose
//! establishes an independently demonstrated capability.
use super::*;

struct Verified<'a>{plan:&'a Value,sections:&'a [Value],response:&'a str}
fn contract<'a>(s:&'a Interaction,answer:&str)->Option<Verified<'a>>{
 let a=&s.answers;let p=&a["actualNativeReportDeliveryContract"];
 if p["schema"]!="asterion.control.native-source-report-delivery/1"||p["actualOriginalOwnerUtteranceSource"]!=s.source||
  p["actualOriginalOwnerUtteranceSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||p["actualOriginalReportObjectiveSource"]!=s.meaning["originalSource"]||
  p["actualOriginalReportMeaningDigest"].as_str()!=digest("control.source-report-original-meaning",&s.meaning).ok().as_deref()||p["actualCurrentKnowledgeRevision"]!=s.knowledge.revision||
  p["actualOriginalArgumentPlanDigest"].as_str()!=digest("control.source-report-argument-plan",&a["argumentPlan"]).ok().as_deref()||
  p["actualExactNativeSectionsDigest"].as_str()!=digest("control.source-report-native-sections",&a["sections"]).ok().as_deref()||
  p["actualCompleteOriginalSourceCoverage"]!=a["actualCompleteOriginalSourceCoverage"]||
  p["actualTargetLanguageNativeGrammarComplete"]!=a["actualTargetLanguageNativeGrammarComplete"]||p["externalEffectsAuthorized"]!=false||
  s.meaning["act"]!="semantic-long-form-synthesis"||a["argumentPlan"]["originalObjective"]!=s.meaning["originalObjective"]||a["argumentPlan"]["sourceTruthNotAltered"]!=true{return None;}
 let response=s.responses.iter().find(|r|r["basis"]=="native-source-planned-long-form-synthesis"&&r["text"].as_str().is_some_and(|v|p["actualExactNativeReportResponseSha256"]==asterion_store::persistence::hash(v.as_bytes()))).and_then(|r|r["text"].as_str())?;
 if response.trim().is_empty()||!answer.contains(response){return None;}
 let sections=a["sections"].as_array()?;
 let exact=sections.iter().map(|section|Some(format!("{}\n{}",section["title"].as_str()?,section["paragraphs"].as_array()?.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?.join("\n\n")))).collect::<Option<Vec<_>>>()?.join("\n\n");
 if exact!=response{return None;}Some(Verified{plan:&a["argumentPlan"],sections,response})
}
fn witness(s:&Interaction,atom:&Atom,w:&Value)->bool{
 if w["atom"]!=json!(atom){return false;}let Some(id)=w["belief"].as_str()else{return false;};
 if let Some(slot)=w["actualBeliefSlot"].as_u64().and_then(|v|usize::try_from(v).ok()){
  return s.knowledge.beliefs.get(slot).and_then(Option::as_ref).is_some_and(|b|b.id==id&&b.atom==*atom&&!b.epistemic.conditional()&&b.valid.contains(s.time)&&json!(b.sources)==w["sources"]);
 }
 s.knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),s.time).any(|b|b.id==id&&b.atom==*atom&&!b.epistemic.conditional()&&json!(b.sources)==w["sources"])
}
fn claims_are_current(s:&Interaction,verified:&Verified<'_>)->Option<bool>{
 let claims=verified.plan["claims"].as_array()?;if claims.is_empty(){return Some(false);}
 let section=verified.sections.iter().find(|r|r["kind"]=="established-source-findings")?;
 if section["sourceClauseCount"].as_u64()!=Some(claims.len()as u64){return None;}
 let text=section["paragraphs"].as_array()?.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?.join("\n");
 let mut covered=BTreeSet::<usize>::new();
 for segment in section["nativeRealization"]["segments"].as_array().into_iter().flatten(){
  let indices=segment["edgeIndices"].as_array()?.iter().map(|v|v.as_u64().and_then(|i|usize::try_from(i).ok()).filter(|i|*i<claims.len())).collect::<Option<Vec<_>>>()?;
  if indices.is_empty()||segment["text"].as_str().is_none_or(|value|value.trim().is_empty()||!text.contains(value))||segment["originalVerifiedSourceClaims"]!=json!(indices.iter().map(|&i|&claims[i]).collect::<Vec<_>>())||indices.iter().any(|i|!covered.insert(*i)){return None;}
 }
 for(index,claim)in claims.iter().enumerate(){
  let atom=decode::<Atom>(&claim["atom"],"reported current source claim").ok()?;
  if atom.validate(true).is_err(){return None;}
  let support=claim["evidence"].as_array().filter(|v|!v.is_empty())?;let contrary=claim["contraryEvidence"].as_array()?;
  if support.iter().any(|w|!witness(s,&atom,w))||contrary.iter().any(|w|!witness(s,&atom.opposite(),w)){return None;}
  let actual_contrary=s.knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),s.time).any(|b|b.atom==atom.opposite()&&!b.epistemic.conditional());
  if actual_contrary!=!contrary.is_empty(){return None;}
  if !covered.contains(&index)&&claim["text"].as_str().is_none_or(|v|v.trim().is_empty()||!text.contains(v)){return None;}
 }
 Some(true)
}
fn target_evidence(s:&Interaction,verified:&Verified<'_>)->bool{
 let programs=s.answers["actualNativeReportSurfacePrograms"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 verified.plan["targetInquiries"].as_array().into_iter().flatten().any(|row|{
  let Ok(atom)=decode::<Atom>(&row["atom"],"source report actual evaluated inquiry")else{return false;};
  let proof=&row["actualProof"];let status=proof["status"].as_str().unwrap_or("");
  if proof["closureComplete"]!=true||!matches!(status,"supported"|"refuted"){return false;}
  if !programs.iter().any(|p|p["actualOriginalTarget"]==*row&&p["actualTargetProofStatus"]==status&&p["actualDeliveredTargetText"].as_str().is_some_and(|text|!text.trim().is_empty()&&verified.response.contains(text))){return false;}
  if atom.validate(true).is_ok(){
   let grounded=if status=="refuted"{atom.opposite()}else{atom.clone()};let rows=if status=="refuted"{&proof["negative"]}else{&proof["positive"]};
   if rows.as_array().is_some_and(|rows|rows.iter().any(|w|witness(s,&grounded,w))){return true;}
  }
  proof["solutions"].as_array().into_iter().flatten().any(|solution|{
   let Ok(bindings)=decode::<Bindings>(&solution["bindings"],"native report exact original solution binding")else{return false;};
   let Ok(mut ground)=semantic::substitute_atom(&atom,&bindings)else{return false;};if status=="refuted"{ground=ground.opposite();}if ground.validate(true).is_err(){return false;}
   solution["evidence"].as_array().is_some_and(|rows|rows.iter().any(|w|witness(s,&ground,w)))
  })
 })
}
fn event_evidence(s:&Interaction,verified:&Verified<'_>)->bool{
 let narrative=&verified.plan["connectedSourceEventNarrative"];
 if narrative["schema"]!="asterion.control.source-topic-event-narrative/1"||narrative["causalIdentificationEstablished"]!=false{return false;}
 let Some(section)=verified.sections.iter().find(|r|r["kind"]=="connected-source-event-narrative"&&r["actualSourceNarrative"]==*narrative)else{return false;};
 let labels=&section["actualNativeSourceNarrativeRealization"]["actualOriginalEventLabels"];
 narrative["actualEventSources"].as_array().into_iter().flatten().any(|row|{
  let event=&row["actualEvent"];let Some(id)=event["event"].as_str()else{return false;};let Some(label)=labels[id].as_str().filter(|text|!text.trim().is_empty()&&verified.response.contains(text))else{return false;};let _=label;
  let Some(facts)=event["originalFactIds"].as_array().filter(|v|!v.is_empty())else{return false;};
  let current=facts.iter().map(|f|s.knowledge.bases.iter().find(|b|Some(b.id.as_str())==f.as_str()&&!b.epistemic.conditional()&&!b.atom.negative&&b.valid.contains(s.time)&&b.atom.arguments.first().and_then(Value::as_str)==Some(id))).collect::<Option<Vec<_>>>();
  let Some(current)=current else{return false;};
  current.iter().any(|f|f.atom.predicate=="event_relation"&&f.atom.arguments.get(1)==Some(&event["predicate"]))&&event["roles"].as_object().is_some_and(|roles|roles.iter().all(|(role,value)|current.iter().any(|f|f.atom.predicate=="event_argument"&&f.atom.arguments.get(1).and_then(Value::as_str)==Some(role.as_str())&&f.atom.arguments.get(2)==Some(value))))
 })
}
pub(super) fn verified_delivery(s:&Interaction,answer:&str)->bool{
 if s.answers["actualNativeReportDeliveryContract"].is_null(){return true;}
 let Some(verified)=contract(s,answer)else{return false;};claims_are_current(s,&verified).is_some()
}
pub(super) fn verified_evidence(s:&Interaction,answer:&str)->bool{
 let Some(verified)=contract(s,answer)else{return false;};
 claims_are_current(s,&verified).is_some_and(|claims|claims||target_evidence(s,&verified)||event_evidence(s,&verified))
}
