//! General response realization for independently verified isolated source
//! worlds. A proof of a relation in one world is not an assertion in the
//! other. Preserve the actual query's joined role tuples, counterevidence,
//! conditional assumptions, and comparison of epistemic changes; use the
//! shared acquired native discourse generator for the proposition surfaces.
use super::*;
const SCHEMA:&str="asterion.control.source-scoped-world-comparison-discourse/1";
fn sha(t:&str)->String{asterion_store::persistence::hash(t.as_bytes())}
fn branch_source_current(s:&Interaction,result:&Value,canonical:&Value)->Result<bool,String>{
 let cp=&result["checkpoint"];
 if result["complete"]!=true||result["baseModified"]!=false||result["externalEffectsAuthorized"]!=false||result["causalIdentificationEstablished"]!=false||result["baseRevision"]!=s.knowledge.revision||cp["phase"]!="complete"||cp["sourceRoot"]!=s.source||cp["base"]["revision"]!=s.knowledge.revision||cp["time"]!=json!(s.time)||cp["queries"]!=canonical["query"]||cp["assumptions"]!=canonical["assumptions"]||cp["retract"]!=canonical["retract"]||cp["replaceOpposites"]!=canonical["replaceOpposites"]||cp["queryExcluded"]!=s.meaning["queryExcluded"]||cp["factual"]!=result["factual"]||cp["alternative"]!=result["alternative"]{return Ok(false);}
 let mut input=json!({"baseRevision":s.knowledge.revision,"queries":canonical["query"],"assumptions":canonical["assumptions"],"retract":canonical["retract"],"replaceOpposites":canonical["replaceOpposites"],"time":s.time,"sourceRoot":s.source});
 if !cp["queryExcluded"].is_null(){input["queryExcluded"]=cp["queryExcluded"].clone();}
 if cp["conversationPurposes"].as_array().is_some_and(|v|!v.is_empty()){input["conversationPurposes"]=cp["conversationPurposes"].clone();}
 // The native branch engine has already independently verified and sealed
 // both worlds at this exact local operation. Reopen its exact input pin
 // and output identities, not another expensive whole reasoning pass.
 Ok(cp["digest"].as_str().is_some_and(|v|v.len()==64)&&cp["binding"]==digest("control.semantic.hypothetical-input",&input)?)
}
fn tuple_label(s:&Interaction,bindings:&Bindings)->String{
 bindings.iter().map(|(role,value)|{let text=value.as_str().map(|v|scoped_subject_label(s,v)).unwrap_or_else(||value.to_string());format!("{role}: {text}")}).collect::<Vec<_>>().join("; ")
}
fn structural_atom(atom:&Atom)->String{format!("{}{}({})",if atom.negative{"¬"}else{""},atom.predicate,atom.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", "))}
fn relation_text(s:&Interaction,atom:&Atom,cache:&mut super::meaning_response::surface_cache::Cache,remaining:&mut u64,c:&AtomicBool)->Result<Value,String>{
 if *remaining>0&&!c.load(Ordering::Acquire){*remaining-=1;if let Some(surface)=super::contextual_exchange::native_surface(s,atom,cache,c)?{return Ok(surface);}}
 Ok(json!({"text":structural_atom(atom),"actualExactOriginalSemanticProposition":atom,"actualStructuralSemanticDescription":true,"actualExactNativeTargetGrammarQualified":false,"actualOriginalNativeRealizationDeferred":true}))
}
fn status_text(language:&str,status:&str)->&'static str{match(language,status){
 ("fr","supported")=>"Étayé dans ce contexte",("fr","conditional")=>"Étayé sous les hypothèses, sans confirmation indépendante",("fr","refuted")=>"Explicitement contredit dans ce contexte",("fr","inconsistent")=>"Éléments contradictoires",("fr",_)=>"Non établi par les éléments disponibles",
 ("de","supported")=>"In diesem Kontext gestützt",("de","conditional")=>"Unter den Annahmen gestützt, nicht unabhängig bestätigt",("de","refuted")=>"In diesem Kontext ausdrücklich widerlegt",("de","inconsistent")=>"Widersprüchliche Belege",("de",_)=>"Durch die verfügbaren Belege nicht festgestellt",
 ("ja","supported")=>"この文脈では支持されます",("ja","conditional")=>"仮定の下で支持されますが独立には確認されていません",("ja","refuted")=>"この文脈では明示的に反証されています",("ja","inconsistent")=>"根拠が矛盾しています",("ja",_)=>"利用できる根拠からは確定していません",
 (_,"supported")=>"Supported in this context",(_,"conditional")=>"Supported under the assumptions, not independently established",(_,"refuted")=>"Explicitly contradicted in this context",(_,"inconsistent")=>"Conflicting evidence",_=>"Not established by the available evidence"}}
fn witness(row:&Value,a:&Atom)->bool{row["atom"]==json!(a)&&row["belief"].as_str().is_some_and(|v|!v.is_empty())&&row["sources"].as_array().is_some_and(|v|!v.is_empty())}
fn branch(s:&Interaction,queries:&[Atom],answer:&Value,label:&str,grant:&Value,cache:&mut super::meaning_response::surface_cache::Cache,remaining:&mut u64,c:&AtomicBool)->Result<Value,String>{
 let vars=queries.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();
 let mut groups=BTreeMap::<String,Value>::new();let mut unresolved=vec![];
 for (field,kind) in [("solutions","supported"),("conditionalSolutions","conditional")]{
  for row in answer[field].as_array().into_iter().flatten(){
   let bindings=decode::<Bindings>(&row["bindings"],"original branch joined role tuple")?;
   if bindings.len()!=vars.len()||vars.iter().any(|v|bindings.get(v).is_none_or(|x|!semantic::variables(x).is_empty()))||kind=="conditional"&&row["sourceTruthIndependentlyEstablished"]!=false{unresolved.push(json!({"originalBranchProofRow":row,"reason":"incomplete original role tuple or conditional scope"}));continue;}
   let expected=queries.iter().map(|a|semantic::substitute_atom(a,&bindings)).collect::<Result<Vec<_>,_>>()?;
   let evidence=row["evidence"].as_array().map(Vec::as_slice).unwrap_or(&[]);
   if expected.len()!=evidence.len()||expected.iter().zip(evidence).any(|(a,w)|a.validate(true).is_err()||!witness(w,a)){unresolved.push(json!({"originalBranchProofRow":row,"reason":"original joined source witnesses unavailable"}));continue;}
   let key=digest("control.exact-world-comparison-binding",&json!([queries,bindings]))?;let id=json!([key,kind]).to_string();
   let group=groups.entry(id).or_insert_with(||json!({"actualOriginalBindingIdentity":key,"actualOriginalBinding":bindings,"actualEpistemicState":kind,"actualGroundedOriginalQuery":expected,"actualIndependentBranchWitnessRows":[],"actualContraryBranchEvidence":[],"sameBindingNotDifferentWorld":true}));
   group["actualIndependentBranchWitnessRows"].as_array_mut().ok_or("E_STATE: world comparison witnesses")?.push(row.clone());
   for contrary in row["contraryEvidence"].as_array().into_iter().flatten(){if !group["actualContraryBranchEvidence"].as_array().is_some_and(|v|v.contains(contrary)){group["actualContraryBranchEvidence"].as_array_mut().ok_or("E_STATE: world comparison contrary")?.push(contrary.clone());}}
  }
 }
 let mut conflicts=vec![];
 for row in answer["conflicts"].as_array().into_iter().flatten(){
  let q=decode::<Atom>(&row["query"],"original conflicting branch query")?;if !queries.contains(&q){unresolved.push(row.clone());continue;}
  let bindings=decode::<Bindings>(&row["bindings"],"original conflicting branch role tuple")?;
  if vars.iter().any(|v|bindings.get(v).is_none_or(|x|!semantic::variables(x).is_empty())){unresolved.push(row.clone());continue;}
  let q=semantic::substitute_atom(&q,&bindings)?;if !witness(&row["positive"],&q)||row["negative"].as_array().is_none_or(|v|v.is_empty()||v.iter().any(|w|!witness(w,&q.opposite()))){unresolved.push(row.clone());continue;}
  let key=digest("control.exact-world-comparison-binding",&json!([queries,bindings]))?;
  conflicts.push(json!({"actualOriginalBindingIdentity":key,"actualOriginalBinding":bindings,"actualConflictingGroundedProposition":q,"actualExactPositiveEvidence":row["positive"],"actualExactNegativeEvidence":row["negative"],"actualOtherOriginalConjunctsNotAssertedByConflict":true}));
 }
 let mut explicit_refutations=vec![];
 for row in answer["conjuncts"].as_array().into_iter().flatten(){
  if row["status"]!="refuted"{continue;}let q=decode::<Atom>(&row["query"],"original refuted branch conjunct")?;if !queries.contains(&q)||q.validate(true).is_err(){unresolved.push(row.clone());continue;}
  let evidence=row["negative"].as_array().map(Vec::as_slice).unwrap_or(&[]);if evidence.is_empty()||evidence.iter().any(|w|!witness(w,&q.opposite())){unresolved.push(row.clone());continue;}
  explicit_refutations.push(json!({"actualOriginalRefutedConjunct":q,"actualExplicitOppositeProposition":q.opposite(),"actualExactOppositeEvidence":evidence,"otherConjunctsNotAssumedFalse":true}));
 }
 let original_status=answer["status"].as_str().unwrap_or("unknown");let mut paragraphs=vec![format!("{label}: {}.",status_text(&s.language,original_status))];let mut grammar_complete=true;
 for group in groups.values_mut(){
  let atoms=decode::<Vec<Atom>>(&group["actualGroundedOriginalQuery"],"grounded world proof propositions")?;
  let mut claims=vec![];
  for a in &atoms{let surface=relation_text(s,a,cache,remaining,c)?;grammar_complete&=surface["actualExactNativeTargetGrammarQualified"]==true;
   claims.push(json!({"atom":a,"text":surface["text"],"actualNativeScopeSurface":surface,"actualWholeOriginalBranchBindingProofDigest":digest("control.world-comparison-original-binding-witnesses",&group["actualIndependentBranchWitnessRows"])? ,"conditional":group["actualEpistemicState"]=="conditional","originalBranchScopeNotActualWorld":true}));}
  let mut local=grant.clone();local["work"]=json!(*remaining);
  let composed=if claims.len()>1&&*remaining>0&&!c.load(Ordering::Acquire){compositional_response::realize(s,&claims,&local,c)?.filter(|(_,r)|r["allOriginalVerifiedSourceClaimsRetained"]==true&&r["originalRelations"].as_u64()==Some(claims.len()as u64))}else{None};
  let (body,receipt)=composed.unwrap_or_else(||(claims.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(if s.language=="ja"{"。"}else{"; "}),Value::Null));
  *remaining=remaining.saturating_sub(receipt["actualOptionalDiscourseWorkUsed"].as_u64().unwrap_or(0));
  let bindings=decode::<Bindings>(&group["actualOriginalBinding"],"world answer role labels")?;let tuple=tuple_label(s,&bindings);
  let kind=group["actualEpistemicState"].as_str().unwrap_or("unknown");let status=status_text(&s.language,kind);
  let text=if tuple.is_empty(){format!("{status}: {body}.")}else{format!("{status} ({tuple}): {body}.")};
  paragraphs.push(text.clone());group["actualRenderedText"]=json!(text);group["actualNativeBranchPropositionSurfaces"]=json!(claims);group["actualWholeNativeBranchDiscourse"]=receipt;
  let mut contrary=vec![];
  for row in group["actualContraryBranchEvidence"].as_array().into_iter().flatten(){let Ok(a)=decode::<Atom>(&row["atom"],"conditional branch counterevidence")else{continue;};if !atoms.iter().any(|p|p.opposite()==a)||!witness(row,&a){continue;}let surface=relation_text(s,&a,cache,remaining,c)?;grammar_complete&=surface["actualExactNativeTargetGrammarQualified"]==true;contrary.push(json!({"atom":a,"actualEvidence":row,"surface":surface}));}
  if !contrary.is_empty(){let values=contrary.iter().filter_map(|r|r["surface"]["text"].as_str()).collect::<Vec<_>>().join("; ");paragraphs.push(format!("{}: {values}.",status_text(&s.language,"inconsistent")));}group["actualRenderedContraryEvidence"]=json!(contrary);
 }
 for row in &mut conflicts{let a=decode::<Atom>(&row["actualConflictingGroundedProposition"],"conflicting world proposition")?;
  let first=relation_text(s,&a,cache,remaining,c)?;let second=relation_text(s,&a.opposite(),cache,remaining,c)?;grammar_complete&=first["actualExactNativeTargetGrammarQualified"]==true&&second["actualExactNativeTargetGrammarQualified"]==true;
  let bindings=decode::<Bindings>(&row["actualOriginalBinding"],"conflicting world tuple")?;let tuple=tuple_label(s,&bindings);
  paragraphs.push(format!("{}{}: {}; {}.",status_text(&s.language,"inconsistent"),if tuple.is_empty(){String::new()}else{format!(" ({tuple})")},first["text"].as_str().unwrap_or(""),second["text"].as_str().unwrap_or("")));row["actualPositiveSurface"]=first;row["actualNegativeSurface"]=second;
 }
 for row in &mut explicit_refutations{let a=decode::<Atom>(&row["actualExplicitOppositeProposition"],"explicit world refutation")?;let surface=relation_text(s,&a,cache,remaining,c)?;grammar_complete&=surface["actualExactNativeTargetGrammarQualified"]==true;paragraphs.push(format!("{}: {}.",status_text(&s.language,"refuted"),surface["text"].as_str().unwrap_or("")));row["actualOppositeSurface"]=surface;}
 if !unresolved.is_empty()||answer["closureComplete"]!=true{
  paragraphs.push(match s.language.as_str(){"fr"=>"Une partie du résultat reste à vérifier ou à restituer.","de"=>"Ein Teil des Ergebnisses bleibt ungeprüft oder nicht wiedergegeben.","ja"=>"一部の結果は未確認または未提示です。",_=>"Part of the result remains unverified or undelivered."}.into());
 }
 let text=paragraphs.join("\n");Ok(json!({"text":text,"actualWorldLabel":label,"actualOriginalQueries":queries,"actualOriginalBranchStatus":original_status,"actualOriginalBranchClosureComplete":answer["closureComplete"],"actualExactBindingGroups":groups.into_values().collect::<Vec<_>>(),"actualExactConflictGroups":conflicts,"actualExplicitConjunctRefutations":explicit_refutations,"actualUnresolvedNativeProofRows":unresolved,"actualCompleteNativeGrammarRealization":grammar_complete,"actualAbsenceNotFalse":true,"actualWorldProofNotExternalObservation":true}))
}
fn states(row:&Value)->BTreeMap<String,(Value,BTreeSet<String>)>{
 let mut out=BTreeMap::<String,(Value,BTreeSet<String>)>::new();
 for g in row["actualExactBindingGroups"].as_array().into_iter().flatten().chain(row["actualExactConflictGroups"].as_array().into_iter().flatten()){
  let Some(key)=g["actualOriginalBindingIdentity"].as_str()else{continue;};let kind=g["actualEpistemicState"].as_str().unwrap_or("inconsistent");out.entry(key.into()).or_insert_with(||(g["actualOriginalBinding"].clone(),BTreeSet::new())).1.insert(kind.into());
 }out
}
fn compare_one(s:&Interaction,queries:&[Atom],factual:&Value,alternative:&Value,query_source:Value,grant:&Value,cache:&mut super::meaning_response::surface_cache::Cache,remaining:&mut u64,c:&AtomicBool)->Result<Value,String>{
 let label=match s.language.as_str(){"fr"=>["Contexte factuel","Sous les hypothèses"],"de"=>["Tatsächlicher Kontext","Unter den Annahmen"],"ja"=>["実際の文脈","仮定の下"],_=>["Factual context","Under the assumptions"]};
 let a=branch(s,queries,factual,label[0],grant,cache,remaining,c)?;let b=branch(s,queries,alternative,label[1],grant,cache,remaining,c)?;
 let left=states(&a);let right=states(&b);let mut delta=vec![];
 for key in left.keys().chain(right.keys()).cloned().collect::<BTreeSet<_>>(){let x=left.get(&key);let y=right.get(&key);let binding=x.or(y).map(|p|p.0.clone()).unwrap_or_default();let l=x.map(|p|p.1.clone()).unwrap_or_default();let r=y.map(|p|p.1.clone()).unwrap_or_default();if l==r{continue;}
  delta.push(json!({"actualOriginalBindingIdentity":key,"actualOriginalBinding":binding,"actualFactualEpistemicStates":l,"actualAlternativeEpistemicStates":r,"actualUnestablishedBindingNotRefuted":true,"actualDifferenceNotPhysicalCausalIdentification":true}));}
 let mut text=format!("{}\n\n{}",a["text"].as_str().unwrap_or(""),b["text"].as_str().unwrap_or(""));
 if !delta.is_empty(){let title=match s.language.as_str(){"fr"=>"Ce qui change dans les résultats établis :","de"=>"Was sich an den belegten Ergebnissen ändert:","ja"=>"根拠から確定した結果の違い：",_=>"What changes in the established results:"};text.push_str("\n\n");text.push_str(title);
  for row in &delta{let bind=decode::<Bindings>(&row["actualOriginalBinding"],"world comparison delta tuple")?;let tuple=tuple_label(s,&bind);let format_states=|v:&Value|{let names=v.as_array().into_iter().flatten().filter_map(Value::as_str).map(|k|status_text(&s.language,k)).collect::<Vec<_>>();if names.is_empty(){status_text(&s.language,"unknown").to_owned()}else{names.join("; ")}};
   text.push('\n');if !tuple.is_empty(){text.push_str(&tuple);text.push_str(": ");}text.push_str(&format!("{} → {}",format_states(&row["actualFactualEpistemicStates"]),format_states(&row["actualAlternativeEpistemicStates"])));
  }
 }
 Ok(json!({"text":text,"actualOriginalQuerySource":query_source,"actualOriginalQueries":queries,"actualFactualWorldDiscourse":a,"actualAlternativeWorldDiscourse":b,"actualExactEpistemicBindingDifferences":delta,"actualOriginalJoinedRolesNotFlattened":true,"actualNoUnrelatedBindingCrossProduct":true,"actualOnlySymbolicWorldComparison":true}))
}
pub(super) fn realize(s:&Interaction,result:&Value,canonical:&Value,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if !branch_source_current(s,result,canonical)?{return Ok(None);}
 let total=grant["work"].as_u64().unwrap_or(0);let mut remaining=total/2;let mut cache=super::meaning_response::surface_cache::Cache::new(grant,total/2,canonical["query"].as_array().map_or(1,Vec::len));
 let queries=decode::<Vec<Atom>>(&canonical["query"],"current original isolated world query")?;
 let cp=&result["checkpoint"];let mut panels=vec![];let original_source=s.meaning["scenarioSourceEvidence"]["querySourceEvidence"]["priorQuerySource"].as_str().unwrap_or(&s.source);
 let original_text=s.meaning["scenarioSourceEvidence"]["querySourceEvidence"]["priorQuestionText"].as_str().unwrap_or(&s.text);
 panels.push(compare_one(s,&queries,&result["factual"],&result["alternative"],json!({"source":original_source,"originalQuestionText":original_text,"actualOriginalQuestionTextSha256":sha(original_text)}),grant,&mut cache,&mut remaining,c)?);
 let mut pending=vec![];
 for (i,row) in result["conversationPurposeComparisons"].as_array().into_iter().flatten().enumerate(){
  let original=&cp["conversationPurposes"][i];let source=row["originalQuestionSource"].as_str().unwrap_or("");let raw=row["originalQuestionText"].as_str().unwrap_or("");
  if !registered_utterance(source)||raw.is_empty()||row["queryIdentity"]!=original["queryIdentity"]||source!=original["originalSource"].as_str().unwrap_or("")||row["originalQuery"]!=original["query"]||row["excludedBinding"]!=original["excludedBinding"]||row["factual"]!=cp["factualPurposeAnswers"][i]||row["alternative"]!=cp["alternativePurposeAnswers"][i]||row["sameVerifiedFactualAndAlternativeClosures"]!=true{pending.push(row.clone());continue;}
  let q=decode::<Vec<Atom>>(&row["originalQuery"],"exact earlier world comparison query")?;
  panels.push(compare_one(s,&q,&row["factual"],&row["alternative"],json!({"source":source,"originalQuestionText":raw,"actualOriginalQuestionTextSha256":sha(raw),"actualOriginalQueryIdentity":row["queryIdentity"]}),grant,&mut cache,&mut remaining,c)?);
 }
 let mut parts=vec![];for (i,panel) in panels.iter().enumerate(){let text=panel["text"].as_str().unwrap_or("");let raw=panel["actualOriginalQuerySource"]["originalQuestionText"].as_str().unwrap_or("");if (i>0||original_source!=s.source)&&!raw.is_empty(){parts.push(format!("« {raw} »\n{text}"));}else{parts.push(text.to_owned());}}
 if !pending.is_empty(){parts.push(match s.language.as_str(){"fr"=>"Certaines questions antérieures restent à rattacher à leurs preuves originales.","de"=>"Einige frühere Fragen sind noch mit ihren Originalbelegen zu verknüpfen.","ja"=>"元の根拠との対応が未確認の以前の質問があります。",_=>"Some earlier questions still need their original proof scopes established."}.into());}
 let caveat=match s.language.as_str(){"fr"=>"Ces résultats décrivent des alternatives symboliques, pas des changements observés ni une causalité démontrée.","de"=>"Diese Ergebnisse beschreiben symbolische Alternativen, keine beobachteten Veränderungen oder nachgewiesene Kausalität.","ja"=>"これは仮定に基づく論理的な比較であり、観測された変化や証明された因果関係ではありません。",_=>"These are evaluated symbolic alternatives, not observed changes or proof of a causal relationship."};parts.push(caveat.into());
 let text=parts.join("\n\n");let used=total/2-remaining+cache.work_used();
 Ok(Some(json!({"schema":SCHEMA,"text":text,"actualOriginalSource":s.source,"actualOriginalTextSha256":sha(&s.text),"actualOriginalHypotheticalInputIdentity":cp["binding"],"actualNativeIndependentlyVerifiedBranchCheckpointIdentity":cp["digest"],"actualOriginalKnowledgeRevision":s.knowledge.revision,"actualOriginalEvaluationTime":s.time,"actualOriginalAssumptions":canonical["assumptions"],"actualOriginalRetractions":canonical["retract"],"actualExactWorldComparisonPanels":panels,"actualUnresolvedOriginalPurposeComparisons":pending,"actualRenderedTextSha256":sha(&text),"actualNativeSurfaceWork":used,"actualScopePreservedNotWorldTruthEstablished":true,"externalEffectsAuthorized":false})))
}
