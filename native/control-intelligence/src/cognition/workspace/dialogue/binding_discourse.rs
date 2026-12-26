//! Answer planning over arbitrary joined variable bindings. Preserve the
//! original WH projection and every witness group; do not interleave claims
//! from different solutions just to sound more natural.
use super::*;
fn label(s:&Interaction,v:&Value)->String{v.as_str().map(|name|scoped_subject_label(s,name)).unwrap_or_else(||v.to_string())}
fn render(s:&Interaction,a:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{
 if s.language=="en"{return realize_scoped_leaf(s,&json!(a),grant,cancel);}
 if let Some(r)=surface_graph::realize_multilingual(s,a,grant,cancel)?{return Ok(r["text"].as_str().map(str::to_owned));}
 Ok(None)
}
pub(super) fn compose(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let queries=atoms(&s.meaning).unwrap_or_default();if s.meaning["act"]!="query"||queries.is_empty()||queries.len()>12||s.answers["status"]!="supported"||s.answers["closureComplete"]!=true||s.meaning["explain"]==true||s.meaning["purposeExplanation"].is_object(){return Ok(None);}
 let variables=queries.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();
 if variables.is_empty()||variables.len()>5{return Ok(None);}
 let mut groups=BTreeMap::<String,Value>::new();let mut omitted=0usize;
 for solution in s.answers["solutions"].as_array().into_iter().flatten(){
  let Ok(bindings)=decode::<Bindings>(&solution["bindings"],"native joined response bindings")else{continue;};
  if variables.iter().any(|v|bindings.get(v).is_none_or(|t|!semantic::variables(t).is_empty())){continue;}
  let projected=variables.iter().filter_map(|v|bindings.get(v).map(|t|(v.clone(),t.clone()))).collect::<Bindings>();let key=json!(projected).to_string();
  if !groups.contains_key(&key)&&groups.len()>=12{omitted+=1;continue;}
  let group=groups.entry(key).or_insert_with(||json!({"actualOriginalBinding":projected,"originalJoinedWitnesses":[]}));
  let witnesses=group["originalJoinedWitnesses"].as_array_mut().unwrap();if !witnesses.contains(solution){witnesses.push(solution.clone());}
 }
 if !(2..=12).contains(&groups.len()){return Ok(None);}
 // If there is a specific answer role (rather than an entire tuple), give
 // the projected labels first and retain all distinct joined memberships.
 let answer=if variables.contains("answer"){Some("answer")}else if variables.len()==1{variables.first().map(String::as_str)}else{None};
 let mut names=BTreeSet::new();let mut paragraphs=vec![];let mut proof=vec![];let mut projected_claims=vec![];let mut surface_budget=10usize;
 for(_,group)in groups{
  if cancel.load(Ordering::Acquire){return Ok(None);}let bindings=decode::<Bindings>(&group["actualOriginalBinding"],"actual retained binding group")?;
  let projected=answer.and_then(|v|bindings.get(v)).map(|v|label(s,v));if let Some(v)=&projected{names.insert(v.clone());}
  // All atoms in the ordinary full conjunction are independently
  // instantiated from the same exact native joined solution.
  let mut claims=vec![];let mut rendered=vec![];let mut seen=BTreeSet::new();for a in &queries{let grounded=semantic::substitute_atom(a,&bindings)?;if grounded.validate(true).is_err()||!seen.insert(grounded.key()){continue;}
   let witnesses=group["originalJoinedWitnesses"].as_array().into_iter().flatten().flat_map(|r|r["evidence"].as_array().into_iter().flatten()).filter(|r|decode::<Atom>(&r["atom"],"actual joined source witness").ok().as_ref()==Some(&grounded)).cloned().collect::<Vec<_>>();
   if witnesses.is_empty(){continue;}
   let prose=if surface_budget>0{surface_budget-=1;render(s,&grounded,grant,cancel)?}else{None};if let Some(t)=&prose{rendered.push(t.clone());}
   claims.push(json!({"atom":grounded,"text":prose,"actualSourceWitnesses":witnesses,"originalBinding":bindings}));
  }
  let whole=claims.len()==queries.iter().map(|a|semantic::substitute_atom(a,&bindings).ok().map(|a|a.key())).collect::<BTreeSet<_>>().len();
  if queries.len()==1&&variables.len()==1&&whole&&claims.len()==1&&claims[0]["text"].is_string(){projected_claims.push(claims[0].clone());}
  // Do not generate a claim composition from only some matching atoms.
  let composition=if whole&&claims.len()>1&&claims.iter().all(|c|c["text"].is_string())&&surface_budget>0{
   surface_budget-=1;if s.language=="en"{let first=compositional_response::realize(s,&claims,grant,cancel)?;if first.is_some(){first}else{surface_graph::compose_joined(s,&claims,grant,cancel)?}}else{surface_graph::multilingual_answer(s,&claims,grant,cancel)?}
  }else{None};
  let detail=composition.as_ref().map(|(t,_)|t.clone()).unwrap_or_else(||rendered.join(if s.language=="ja"{""}else{" "}));
  // A single answer-role value normally needs no repeated proposition
  // paragraph. Multiple variables or original constraints do need their
  // exact association exposed, not flattened into a bag of names.
  if queries.len()>1||variables.len()>1{
   let title=projected.unwrap_or_else(||bindings.iter().map(|(v,t)|format!("{v}: {}",label(s,t))).collect::<Vec<_>>().join("; "));
   if detail.is_empty(){paragraphs.push(title);}else{paragraphs.push(format!("{title}: {detail}"));}
  }
  proof.push(json!({"actualOriginalBindingGroup":group,"groundedOriginalClaims":claims,"wholeConjunctionWitnessed":whole,"nativeClaimComposition":composition.map(|(_,v)|v),"distinctBindingMembershipPreserved":true}));
 }
 let intro=match s.language.as_str(){"fr"=>"Les réponses établies par les éléments disponibles :","de"=>"Die durch die vorhandenen Belege gestützten Antworten:","ja"=>"根拠から確認できる回答：",_=>"The supported answers are:"};
 // A single projected role has independent binding memberships, not a
 // joined cross-product. Surface conjunction is valid only when exactly
 // one fully witnessed ground proposition represents every projected value.
 let mut projected_realization=Value::Null;let mut generated=None;
 if omitted==0&&queries.len()==1&&variables.len()==1&&projected_claims.len()==proof.len()&&(2..=6).contains(&projected_claims.len())&&surface_budget>0{
  let candidate=if s.language=="en"{compositional_response::realize(s,&projected_claims,grant,cancel)?.filter(|(_,r)|r["verifiedCoveredRelations"].as_u64()==Some(projected_claims.len()as u64)&&r["allOriginalVerifiedSourceClaimsRetained"]==true)}else{surface_graph::multilingual_answer(s,&projected_claims,grant,cancel)?.filter(|(_,r)|r["allOriginalPropositionsReplayed"]==true)};
  if let Some((text,witness))=candidate.filter(|(t,_)|!t.trim().is_empty()){projected_realization=json!({"exactIndependentBindingMemberships":projected_claims,"sourceTrainedSurfaceReplay":witness,"bindingGroupsNotJoined":true,"allProjectedValuesRepresented":true});generated=Some(text);}
 }
 let mut text=generated.unwrap_or_else(||if !names.is_empty(){format!("{intro} {}",names.into_iter().collect::<Vec<_>>().join(", "))}else{intro.into()});
 if !paragraphs.is_empty(){text.push_str("\n");text.push_str(&paragraphs.join("\n"));}
 if omitted>0{text.push_str("\nAdditional joined bindings remain in the structured answer.");}
 Ok(Some(json!({"operator":"native-binding-partitioned-answer","text":text,"originalQuestionVariables":variables,"actualBindingGroups":proof,"nativeProjectedBindingSurface":projected_realization,"surfaceSearchesBounded":true,"allOriginalJoinedAnswerReceiptsRetainedByOriginalQuery":true,"unshownBindingRows":omitted,"namedBindingsNotCrossCombined":true,"externalEffectsAuthorized":false})))
}
