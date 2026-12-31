//! Practical answers grounded in exact original text when an owner asks
//! about the requirements or hypothetical consequences described in that
//! text. Distinguish reading a source from querying a live capability.
use super::*;
#[path="document_role_relevance.rs"]mod document_role_relevance;
#[path="document_semantic_answer.rs"]mod document_semantic_answer;
#[path="document_counterfactual_continuity.rs"]mod document_counterfactual_continuity;
#[path="document_scenario_context.rs"]mod document_scenario_context;
pub(super) fn scenario_correction_first(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{document_scenario_context::correct_first(s,grant,c)}
pub(super) fn scenario_roots(s:&Interaction)->BTreeSet<String>{let mut roots=document_scenario_context::roots(s);roots.extend(document_counterfactual_continuity::roots(s));roots}
pub(super) fn counterfactual_surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{document_counterfactual_continuity::surviving(s,removed)}
pub(super) fn retained_clause_roots(s:&Interaction)->BTreeSet<String>{document_role_relevance::cache_roots(s)}
pub(super) fn retained_clause_surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{document_role_relevance::cache_surviving(s,removed)}
pub(super) fn scenario_surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{document_scenario_context::surviving(s,removed)}
#[path="document_structured_observation.rs"]mod document_structured_observation;
#[path="visual_document_information_hierarchy.rs"]mod visual_document_information_hierarchy;
pub(super) fn independent_structured_inventory(original:&str,c:&AtomicBool)->Result<Value,String>{document_structured_observation::inventory(original,c)}
pub(super) fn original_structured_inventory_with_grant(original:&str,memory:u64,c:&AtomicBool)->Result<Value,String>{document_structured_observation::inventory_with_grant(original,memory,c)}
pub(super) fn verified_structured_document_form_candidate(s:&Interaction)->Result<bool,String>{Ok(s.evidence.verified_artifact_document_refs()?.iter().any(|(_,_,_,text)|document_structured_observation::record_form_candidate(text)))}
fn normative_question(text:&str)->bool{
 if !text.trim_end().ends_with(['?','？']){return false;}
 let terms=text.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_owned).collect::<BTreeSet<_>>();
 terms.iter().any(|w|matches!(w.as_str(),"must"|"should"|"would"|"ought"|"if"|"assuming"|"suppose"|"required"|"doit"|"devrait"|"faudrait"|"si"|"muss"|"sollte"|"würde"|"wenn"|"falls"))
}
fn explicit_source_question(text:&str)->bool{let lower=text.to_lowercase();let q=lower.split(|c:char|!c.is_alphanumeric()).collect::<BTreeSet<_>>();q.iter().any(|w|matches!(*w,"document"|"manual"|"report"|"source"|"policy"|"specification"|"file"|"pdf"|"notes"|"attachment"|"caption"|"figure"|"diagram"|"screenshot"))||lower.contains("according to")}
const DOCUMENT_FOCUS:&str="sourceDocumentDiscourseFocus";
fn remember_source_scope(s:&mut Interaction,roots:&BTreeSet<String>,terms:&BTreeSet<String>)->Result<(),String>{
 let docs=s.evidence.explanatory_prose_documents()?;let selected=docs.as_array().into_iter().flatten().filter(|d|d["sourceId"].as_str().is_some_and(|id|roots.contains(id))).map(|d|json!({"sourceRoot":d["sourceId"],"sourceSha256":d["sourceSha256"],"sourceScopeDigest":d["sourceScopeDigest"]})).collect::<Vec<_>>();if selected.is_empty(){return Ok(());}let record=json!({"schema":"asterion.control.source-document-discourse-focus/1","originalOwnerSource":s.source,"originalRequestText":s.text,"originalRequestLanguage":s.language,"originalQueryEvidenceTerms":terms,"selectedSourcePins":selected,"originalAdmittedSourcePins":docs.as_array().into_iter().flatten().map(|d|json!({"sourceRoot":d["sourceId"],"sourceSha256":d["sourceSha256"],"sourceScopeDigest":d["sourceScopeDigest"]})).collect::<Vec<_>>(),"originalDocumentBytesNotPersisted":true,"sourcePermissionNotInferredFromHistory":true});if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[DOCUMENT_FOCUS]=record;Ok(())
}
/// Exact retained original document question metadata; no document bytes
/// or authority are copied into the shared intent graph.
pub(super) fn current_document_objective(s:&Interaction)->Option<Value>{
 let focus=&s.discourse[DOCUMENT_FOCUS];
 (s.meaning["act"]=="source-grounded-document-explanation"&&focus["schema"]=="asterion.control.source-document-discourse-focus/1"&&focus["originalOwnerSource"]==s.source&&focus["originalRequestText"]==s.text&&focus["originalAdmittedSourcePins"].as_array().is_some_and(|p|!p.is_empty())).then(||focus.clone())
}
fn exact_pins(s:&Interaction,focus:&Value)->Result<bool,String>{
 let docs=s.evidence.explanatory_prose_documents()?;let Some(pins)=focus["originalAdmittedSourcePins"].as_array().filter(|p|!p.is_empty())else{return Ok(false);};let Some(current)=docs.as_array()else{return Ok(false);};
 Ok(pins.len()==current.len()&&pins.iter().all(|p|current.iter().any(|d|d["sourceId"]==p["sourceRoot"]&&d["sourceSha256"]==p["sourceSha256"]&&d["sourceScopeDigest"]==p["sourceScopeDigest"])))
}
/// Explicit contextual continuation of an already admitted read-only source
/// question. Re-read only with the same exact currently granted originals.
pub(super) fn resume_original(s:&mut Interaction,focus:&Value,identity:&str,witness:&Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let Some(raw)=focus["originalRequestText"].as_str().filter(|v|!v.is_empty()&&v.len()<=4096)else{return Ok(false);};let Some(source)=focus["originalOwnerSource"].as_str().filter(|id|registered_utterance(id))else{return Ok(false);};
 let language=witness["sourceLanguage"].as_str().unwrap_or(&s.language).to_owned();
 if !exact_pins(s,focus)?{
  let text=match language.as_str(){"fr"=>"Je retrouve la question précédente, mais les documents d’origine ne sont pas tous actuellement autorisés dans leur version exacte.","de"=>"Ich habe die frühere Frage gefunden, aber nicht alle Originaldokumente liegen aktuell in der exakt autorisierten Fassung vor.","ja"=>"以前の質問は確認できましたが、元の資料の同一版への現在の許可を確認できません。",_=>"I found the earlier question, but I don't currently have authorization for the exact same original documents."};
  s.meaning=json!({"act":"source-context-review","selectedIntentIdentity":identity,"originalQuestionSource":source,"contextualResumeWitness":witness,"sourcePermissionNotInferredFromHistory":true,"externalEffectsAuthorized":false});
  s.answers=json!({"status":"original-document-scope-unavailable","originalQuestionSource":source,"currentExactSourceRevalidation":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text}));s.language=language;s.phase="done".into();s.pending=None;s.blocker=Value::Null;return Ok(true);
 }
 let original_language=focus["originalRequestLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).unwrap_or("en").to_owned();
 let current_text=std::mem::replace(&mut s.text,raw.to_owned());let current_language=std::mem::replace(&mut s.language,original_language.clone());
 let result=answer(s,grant,c,false);s.text=current_text;s.language=current_language;let answered=result?;if !answered{return Ok(false);}
 // Replayed source reading is not another owner utterance. Keep the
 // original objective identity and distinguish current reference text.
 s.meaning["selectedIntentIdentity"]=json!(identity);s.meaning["originalReplayedDocumentQuestion"]=json!({"source":source,"originalText":raw,"exactSourceScopeRevalidated":true,"currentOwnerReferenceSource":s.source,"originalQuestionNotReauthored":true});s.meaning["contextualResumeWitness"]=witness.clone();
 s.answers["originalDocumentQuestionReplayed"]=s.meaning["originalReplayedDocumentQuestion"].clone();super::document_native_query_proof::bind_replayed_question(s,raw,source)?;
 // Native answer uses the original source question language; never claim
 // it was translated to the new reference language automatically.
 s.language=original_language;
 s.discourse[DOCUMENT_FOCUS]=focus.clone();
 Ok(true)
}
/// A contextual retrieval hint is available only when the immediate prior
/// original request and every selected exact document scope are still
/// independently present in the current owner-authorized source packet.
fn contextual_source_focus(s:&Interaction)->Result<Option<Value>,String>{let focus=&s.discourse[DOCUMENT_FOCUS];if focus["schema"]!="asterion.control.source-document-discourse-focus/1"||s.discourse["sourceConversationIntentGraph"].as_array().and_then(|v|v.first()).is_none_or(|r|r["originalSource"]!=focus["originalOwnerSource"]&&r["originalSource"]!=focus["latestSourceContinuation"]){return Ok(None);}let docs=s.evidence.explanatory_prose_documents()?;let Some(pins)=focus["selectedSourcePins"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};if !pins.iter().all(|p|docs.as_array().into_iter().flatten().any(|d|d["sourceId"]==p["sourceRoot"]&&d["sourceSha256"]==p["sourceSha256"]&&d["sourceScopeDigest"]==p["sourceScopeDigest"])){return Ok(None);}Ok(Some(focus.clone()))}
fn finish_scoped(s:&mut Interaction,mut plan:Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 document_role_relevance::retain_exact_clause_cache(s,&plan,grant)?;
 let scenario=document_scenario_context::assess(s,&plan,grant,c)?;let scenario_established=scenario["actualScenarioInterpretationEstablished"]==true;
 if plan["actualSourceDiscourseComposition"].is_object(){let assessed=document_role_relevance::circumstance_assessment(s,&plan["actualSourceDiscourseComposition"],grant,c)?;plan["actualSourceDiscourseComposition"]["actualCurrentQuestionCircumstanceAssessment"]=assessed;}
 let (direct_semantics,mut direct_statements)=document_semantic_answer::interpret(s,&plan,grant,c)?;plan["actualAttributedOrdinarySemanticResponse"]=direct_semantics;
 if let Some((receipt,text))=super::source_rule_dialogue::for_original_source_question(s,Some(&plan),grant,c)?{plan["actualNativeIndependentlyQualifiedSourceRuleAnswer"]=receipt;direct_statements.push(text);}
 if let Some((receipt,text))=dialogue::source_event_from_cached_request_contract(s,&plan,grant,c)?{plan["actualCommonOriginalSourceEventProofAnswer"]=receipt;direct_statements.push(text);}
 let (counterfactual_comparison,counterfactual_statements)=document_counterfactual_continuity::retain_compare(s,&plan["actualSourceDiscourseComposition"]["actualCurrentQuestionCircumstanceAssessment"],grant,c)?;plan["actualCrossTurnCounterfactualComparison"]=counterfactual_comparison;
 let Some(facets)=plan["actualRequestFacets"].as_array()else{return Ok(false);};let roots=plan["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if roots.is_empty(){return Ok(false);}let lang=s.language.as_str();let mut paragraphs=vec![match lang{"fr"=>"Voici les éléments du document qui répondent aux différentes parties de votre demande.","de"=>"Hier sind die relevanten Aussagen der ausgewählten Dokumente zu den einzelnen Teilen deiner Anfrage.","ja"=>"選択された資料の記述を、依頼の各部分ごとに整理します。",_=>"Here are the source statements relevant to the separate parts of your request."}.to_owned()];if scenario_established{paragraphs=scenario["actualScenarioConsequences"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();}let mut passages=vec![];let mut terms=BTreeSet::new();let mut printed=BTreeSet::new();
 for facet in facets{terms.extend(facet["queryEvidenceTerms"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));let label=facet["originalRequestFacet"]["originalRoleSourceText"].as_str().filter(|v|!v.trim().is_empty()).unwrap_or_else(||facet["actualOriginalRequestObligation"]["originalPredicate"].as_str().unwrap_or(""));let title=label.chars().take(240).collect::<String>();let mut lines=vec![format!("**{}**",title.trim())];let mut recovered=0;for row in facet["actualRelevantOriginalSources"].as_array().into_iter().flatten(){let source=&row["actualOriginalSourceWitness"];let Some(text)=source["exactOriginalText"].as_str()else{continue;};let key=json!([row["sourceRoot"],source["exactOriginalByteSpan"]]).to_string();let mut p=source.clone();p["sourceRoot"]=row["sourceRoot"].clone();p["sourceSha256"]=source["actualSelectedSourceSha256"].clone();p["sourceScopeDigest"]=source["actualSourceScopeDigest"].clone();p["actualSourceRoleGraphReference"]=row["actualSourceRoleGraphReference"].clone();if let Some(reference)=row["actualFocusedOriginalSemanticAcquisitionReference"].as_str(){if plan["actualCanonicalFocusedSemanticReceipts"].get(reference).is_some(){p["actualFocusedOriginalSemanticAcquisitionReference"]=json!(reference);}}else if !row["actualFocusedOriginalSemanticAcquisition"].is_null(){p["actualFocusedOriginalSemanticAcquisitionReference"]=json!(asterion_store::persistence::hash(row["actualFocusedOriginalSemanticAcquisition"].to_string().as_bytes()));}p["actualFocusedOriginalSemanticAcquisitionReferences"]=row["actualFocusedOriginalSemanticAcquisitionReferences"].clone();p["originalRequestFacet"]=facet["originalRequestFacet"].clone();passages.push(p);recovered+=1;if printed.insert(key){lines.push(format!("• {text}"));}}
  if recovered==0{lines.push(match lang{"fr"=>"Je n’ai pas retrouvé de passage suffisant pour établir ce point.","de"=>"Für diesen Punkt habe ich keine hinreichende Originalstelle gefunden.","ja"=>"この点を確定できる資料の記述は見つかっていません。",_=>"I haven't recovered a sufficient original passage for this part."}.into());}else if lines.len()==1{lines.push(match lang{"fr"=>"Ce point renvoie aux mêmes passages cités ci-dessus.","de"=>"Dieser Punkt bezieht sich auf dieselben oben zitierten Stellen.","ja"=>"この点も、上記と同じ資料の記述に関連します。",_=>"This part refers to the same original passages quoted above."}.into());}if !scenario_established||recovered==0{paragraphs.push(lines.join("\n"));}
 }
 if passages.is_empty(){return Ok(false);}
 let composed=document_role_relevance::realize_source_conditionals(s,&plan["actualSourceDiscourseComposition"],grant,c)?;
 let insertion=usize::from(!paragraphs.is_empty());paragraphs.splice(insertion..insertion,counterfactual_statements.into_iter().chain(composed).chain(direct_statements));
 // Exact source proof stays in the common plan. Surface relevant
 // conditional/temporal relations under actual remaining resources,
 // never always stop at the third implication or second temporal chain.
 let surface_limit=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/32;
 let mut surface_bytes=paragraphs.iter().map(|t|t.len()as u64).fold(0u64,u64::saturating_add);
 let mut surface_remaining=grant["work"].as_u64().unwrap_or(4096);
 let mut displayed=BTreeSet::<String>::new();displayed.extend(paragraphs.iter().cloned());
 let mut unresolved_surface=0usize;let mut resource_deferred=0usize;let mut implication_rendered=0usize;let mut temporal_rendered=0usize;
 let mut implications=plan["actualSourceLinkedConditionalImplications"].as_array().into_iter().flatten().collect::<Vec<_>>();
 // Contrary evidence gets attention before purely supportive optional
 // explanations; the source's native proof order is retained within each.
 implications.sort_by_key(|row|row["contrarySourcePremiseEvidence"]!=true);
 let implication_count=implications.len();
 for implication in implications{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source relationship realization".into());}
  let cost=super::json_wire_extent(implication).div_ceil(128).max(1);
  if cost>surface_remaining||surface_bytes>=surface_limit{resource_deferred+=1;continue;}
  surface_remaining-=cost;let mut local=grant.clone();local["work"]=json!(surface_remaining.max(1));
  let Some(text)=dialogue::realize_document_conclusion(s,&implication["conditionalConclusion"],&local,c)?else{unresolved_surface+=1;continue;};
  let rendered=if implication["contrarySourcePremiseEvidence"]==true{match lang{"fr"=>format!("Une déduction en faveur de ceci est contestée par des éléments contraires : {text}."),"de"=>format!("Eine mögliche Herleitung wird durch entgegenstehende Belege in Frage gestellt: {text}."),"ja"=>format!("この推論には矛盾する根拠があります：{text}"),_=>format!("There is contrary evidence affecting this possible conclusion: {text}.")}}
  else{match lang{"fr"=>format!("Si les prémisses citées des sources sont retenues, leur règle implique : {text}"),"de"=>format!("Wenn die zitierten Quellenvoraussetzungen gelten, folgt aus ihrer Regel: {text}"),"ja"=>format!("引用した資料の前提が成立するなら、その規則から次の内容が導かれます：{text}"),_=>format!("If the quoted source premises hold, their recorded rule implies: {text}")}};
  if surface_bytes.saturating_add(rendered.len()as u64)>surface_limit{resource_deferred+=1;continue;}
  implication_rendered+=1;if displayed.insert(rendered.clone()){surface_bytes+=rendered.len()as u64;paragraphs.push(rendered);}
 }
 let composition=&plan["actualSourceDiscourseComposition"];
 if composition["unresolvedOriginalRulePremises"].as_array().is_some_and(|v|!v.is_empty()){paragraphs.push(match lang{"fr"=>"Certaines conditions des règles restent à établir ensemble ; je ne peux donc pas en déduire leur conclusion.","de"=>"Einige Regelvoraussetzungen sind nicht gemeinsam belegt; daraus kann ich die Schlussfolgerung noch nicht ableiten.","ja"=>"いくつかの規則の前提は同時に確認できていないため、その結論はまだ導けません。",_=>"Some rule prerequisites have not been established together, so their conclusions remain unresolved."}.into());}
 let mut temporal=composition["actualStrictTemporalSourceChains"].as_array().into_iter().flatten().collect::<Vec<_>>();temporal.sort_by_key(|row|row["contraryOrderingEvidence"]!=true);let temporal_count=temporal.len();
 let revalidated=composition["revalidatedOriginalClauseReceipts"].as_array().into_iter().flatten().map(|r|(json!([r["actualOriginalSourceRoot"],r["exactOriginalClauseByteSpan"],r["exactOriginalClauseSha256"]]).to_string(),r)).collect::<BTreeMap<_,_>>();
 for chain in temporal{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source temporal realization".into());}
  let cost=super::json_wire_extent(chain).div_ceil(128).max(1);if cost>surface_remaining||surface_bytes>=surface_limit{resource_deferred+=1;continue;}surface_remaining-=cost;
  let rendered=if chain["contraryOrderingEvidence"]==true{match lang{"fr"=>"Les sources donnent un ordre temporel contradictoire.","de"=>"Die Quellen enthalten widersprüchliche Zeitfolgen.","ja"=>"資料の時間順序には矛盾があります。",_=>"The sources contain conflicting temporal order evidence."}.to_owned()}
  else{let mut original=Vec::<&str>::new();let mut complete=true;for step in chain["strictTemporalSourceSteps"].as_array().into_iter().flatten(){let pin=&step["originalSourceReceipt"];let key=json!([pin["actualOriginalSourceRoot"],pin["exactOriginalClauseByteSpan"],pin["exactOriginalClauseSha256"]]).to_string();let raw=revalidated.get(&key).and_then(|r|r["exactOriginalClauseText"].as_str());if let Some(raw)=raw{if !original.contains(&raw){original.push(raw);}}else{complete=false;}}
   if !complete||original.is_empty(){unresolved_surface+=1;continue;}
   let intro=match lang{"fr"=>"L’ordre temporel décrit par ces passages peut être composé, sans établir de causalité :","de"=>"Die in diesen Passagen beschriebene Zeitfolge lässt sich verbinden, ohne Kausalität zu behaupten:","ja"=>"次の資料の時間順序は結合できますが、因果関係を示すものではありません。",_=>"The temporal ordering described in these passages composes, without establishing causation:"};format!("{intro}\n{}",original.join("\n"))};
  if surface_bytes.saturating_add(rendered.len()as u64)>surface_limit{resource_deferred+=1;continue;}
  temporal_rendered+=1;if displayed.insert(rendered.clone()){surface_bytes+=rendered.len()as u64;paragraphs.push(rendered);}
 }
 plan["actualOriginalSourceRelationshipSurfaceDelivery"]=json!({"actualOriginalConditionalImplications":implication_count,"actualConditionalImplicationsRealized":implication_rendered,"actualOriginalTemporalChains":temporal_count,"actualTemporalChainsRealized":temporal_rendered,"actualResourceDeferredRelationshipSurfaces":resource_deferred,"actualUnresolvedRelationshipSurfaces":unresolved_surface,"exactOriginalSourceProofRemainsAvailable":true,"actualSurfaceCoverageNotAllOriginalObjectiveFulfilled":true});
 if resource_deferred>0||unresolved_surface>0{paragraphs.push(match lang{"fr"=>"Certaines relations entre les sources restent à formuler ou à préciser.","de"=>"Einige Quellenbeziehungen bleiben noch auszuarbeiten oder zu klären.","ja"=>"資料間の関係にはまだ表現または明確化できていないものがあります。",_=>"Some source relationships remain to be expressed or resolved."}.into());}
 if plan["omittedFacetCount"].as_u64().unwrap_or(0)>0||plan["actualUnallocatedOriginalSemanticClauseCount"].as_u64().unwrap_or(0)>0{paragraphs.push(match lang{"fr"=>"D’autres parties de la demande restent hors de cette lecture limitée.","de"=>"Weitere Teile der Anfrage bleiben außerhalb dieser begrenzten Auswertung.","ja"=>"今回の範囲外の依頼項目が残っています。",_=>"Other parts of the request remain outside this bounded reading."}.into());}paragraphs.push(match lang{"fr"=>"Il s’agit des déclarations et conditions des sources, et non de la preuve qu’une mise en œuvre ou une action a effectivement réussi.","de"=>"Das sind Aussagen und Bedingungen der Quellen, kein unabhängiger Nachweis einer erfolgreichen Umsetzung oder Handlung.","ja"=>"これは資料の記述と条件であり、実装や実際の操作の成功を確認したものではありません。",_=>"These are attributed source statements and conditions, not independent evidence that implementation or an action actually succeeded."}.into());
 remember_source_scope(s,&roots,&terms)?;document_role_relevance::retain_source_composition(s,&plan["actualSourceDiscourseComposition"]);s.meaning=json!({"act":"source-grounded-document-explanation","composition":"source-scoped-document-discourse/1","utteranceSource":s.source,"operandSources":roots,"sourceObligationContract":document_role_relevance::compact_contract_view(&plan["actualOriginalRequestContract"]),"actualScenarioContextDigest":scenario["actualSourceScenarioState"]["digest"],"sourceCoverageComplete":false,"externalEffectsAuthorized":false});s.answers=json!({"status":if scenario_established{"source-grounded-hypothetical-scenario"}else{"source-grounded-original-document-excerpts"},"actualSourceScenarioAssessment":scenario,"crossFormatOriginalDocumentRoleReading":plan,"actualOriginalPassages":passages,"sourceTruthIndependentlyEstablished":false,"sourceCoverageComplete":false,"semanticProofEstablished":false,"actualBoundedExactSourceFastPathUsed":true,"externalEffectsAuthorized":false});s.responses.push(json!({"text":paragraphs.join("\n\n"),"basis":"acquired-source-clause-scoped-discourse"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;let _=super::document_native_query_proof::begin(s,&plan,grant,c)?;Ok(true)
}
fn finish_roles(s:&mut Interaction,reading:Value)->Result<bool,String>{let rows=reading["actualRoleRankedOriginalSources"].as_array().cloned().unwrap_or_default();if rows.is_empty(){return Ok(false);}let roots=rows.iter().filter_map(|r|r["sourceRoot"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();let fast=reading["actualBoundedExactSourceFastPathUsed"]==true;let literal=explicit_literal_excerpt(&s.text);let mut lines=vec![if literal{"Based on the selected source's relevant statements:".to_owned()}else{"I found these relevant original passages, but I have not established the requested semantic conclusion.".to_owned()}];let mut seen=BTreeSet::<String>::new();let mut qualifiers=Vec::<String>::new();for r in rows.iter().take(3){let w=&r["actualOriginalSourceWitness"];if let Some(text)=w["exactOriginalText"].as_str().or_else(||w["actualOriginalSourceLabelWitness"]["value"].as_str()){let clauses=r["actualRelevantExactSourceClauses"].as_array().into_iter().flatten().filter_map(|v|v["exactOriginalText"].as_str()).collect::<Vec<_>>();let texts=if text.len()>420&&!clauses.is_empty(){clauses}else{vec![text]};for text in texts{if seen.insert(text.into()){let page=w["originalPdfPage"].as_u64().map(|n|format!(" (PDF page {n})")).unwrap_or_default();let conditional=if r["conditionalSourceRecognition"]==true{" [conditional visual text reading]"}else{""};lines.push(format!("• {text}{page}{conditional}"));if lines.len()>=7{break;}}}}else if let Some(pointer)=w["exactOriginalJsonPointer"].as_str(){let value=&w["actualOriginalTypedValue"];lines.push(format!("• {pointer}: {}",value.as_str().map(str::to_owned).unwrap_or_else(||value.to_string())));}for next in r["actualAdjacentOriginalSourceContext"].as_array().into_iter().flatten(){let Some(text)=next["exactOriginalText"].as_str()else{continue;};let low=text.to_lowercase();let qualifier=low.split(|c:char|!c.is_alphanumeric()).any(|v|matches!(v,"unless"|"except"|"otherwise"|"if"|"when"|"must"|"not"|"never"|"required"));if qualifier&&text.len()<=400{qualifiers.push(text.to_owned());}}}for text in qualifiers.into_iter().filter(|v|seen.insert(v.clone())).take(2){lines.push(format!("  Nearby source condition: {text}"));}
 if lines.len()==1{return Ok(false);}lines.push("These are attributed source statements and conditions, not independent proof of implementation, real-world truth, or the absence of other requirements.".into());let terms=s.text.split(|c:char|!c.is_alphanumeric()).filter(|w|w.len()>2).map(str::to_lowercase).collect::<BTreeSet<_>>();remember_source_scope(s,&roots,&terms)?;s.meaning=json!({"act":"source-grounded-document-explanation","composition":"cross-format-source-role-relevance/1","utteranceSource":s.source,"operandSources":roots,"sourceCoverageComplete":false,"externalEffectsAuthorized":false});let passages=rows.iter().map(|r|{let mut p=r["actualOriginalSourceWitness"].clone();p["sourceRoot"]=r["sourceRoot"].clone();p["sourceSha256"]=p["actualSelectedSourceSha256"].clone();p["sourceScopeDigest"]=p["actualSourceScopeDigest"].clone();p["sourceModality"]=r["sourceModality"].clone();p["actualRelevantExactSourceClauses"]=r["actualRelevantExactSourceClauses"].clone();p["retrievalWitness"]=json!({"actualRetrievalScore":r["actualCandidateRelevanceScore"].as_f64().or_else(||r["actualLexicalRelevance"].as_f64()),"actualRoleAlignedRelevance":r["actualRoleAlignedRelevance"],"actualExactSourceRoleMarkers":r["actualExactSourceRoleMarkers"]});p}).collect::<Vec<_>>();s.answers=json!({"status":"source-grounded-original-document-excerpts","crossFormatOriginalDocumentRoleReading":reading,"actualOriginalPassages":passages,"sourceTruthIndependentlyEstablished":false,"sourceCoverageComplete":false,"semanticProofEstablished":false,"actualLiteralExcerptObjective":literal,"actualRequestedSemanticConclusionEstablished":false,"objectiveComplete":false,"actualLiteralExcerptDelivered":literal,"actualBoundedExactSourceFastPathUsed":fast,"externalEffectsAuthorized":false});s.responses.push(json!({"text":lines.join("\n"),"basis":if fast{"bounded-exact-original-source-role-markers"}else{"actual-native-source-role-aligned-relevance"}}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;Ok(true)}
fn finish_structured(s:&mut Interaction,reading:Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{let roots=reading["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let Some(answer)=reading["answerText"].as_str().filter(|v|!v.is_empty()).map(str::to_owned)else{return Ok(false);};if roots.is_empty(){return Ok(false);}let terms=s.text.split(|c:char|!c.is_alphanumeric()).filter(|w|w.len()>2).map(str::to_lowercase).collect::<BTreeSet<_>>();remember_source_scope(s,&roots,&terms)?;let mut candidate=Value::Null;let wants_visual=terms.iter().any(|w|matches!(w.as_str(),"chart"|"graph"|"plot"|"visualize"|"visualise"|"visualization"|"visualisation"))&&terms.iter().any(|w|matches!(w.as_str(),"show"|"make"|"create"|"draw"|"visualize"|"visualise"|"plot"|"present"));if wants_visual{let representation=&reading["conditionalVisualRepresentation"];let source_rows=representation["sourceRows"].as_array().cloned().unwrap_or_default();let metric=representation["actualOriginalMetricLabel"].as_str().unwrap_or("source value");let units=source_rows.iter().filter_map(|r|r["numericInterpretation"]["literalUnit"].as_str()).collect::<BTreeSet<_>>();if source_rows.len()>=2&&source_rows.len()<=128&&units.len()<=1&&source_rows.iter().any(|r|r["numericInterpretation"]["value"].is_number())&&source_rows.iter().all(|r|r["originalLabel"].as_str().is_some_and(|s|s.len()<=360)&&r["originalValue"].as_str().is_some_and(|s|s.len()<=360)){let rows=source_rows.iter().map(|r|json!({"Source row":r["originalLabel"],"Recorded value":r["numericInterpretation"]["value"],"Original field":r["originalValue"]})).collect::<Vec<_>>();let held=super::super::engineering::resident_bytes(&reading)?.saturating_mul(2);let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20).saturating_sub(held);if memory>=64<<20{let mut child=grant.clone();child["memoryBytes"]=json!(memory);let request=json!({"objective":s.text,"originalRequest":s.text,"sourceRoot":s.source,"source":{"title":metric.chars().take(180).collect::<String>(),"unit":units.first().copied().unwrap_or(""),"caption":"Recorded exact selected source fields; missing numeric values are not zero.","rows":rows},"grant":child});match super::super::engineering::visual_document::compose(&request,c){Ok(v)if v["actualDocumentSourceCreated"]==true&&v["actualVisualRenderedInThisRequest"]==false&&v["sourceRoot"]==s.source&&v["publicationAuthorized"]==false&&v["externalEffectsAuthorized"]==false=>candidate=v,Err(e)if e.starts_with("E_CANCELLED:")=>return Err(e),_=>{}}}}}
 let visual_created=!candidate.is_null();let unresolved_correspondence=reading["actualCompleteSelectedRowCorrespondence"]==false;s.meaning=json!({"act":"source-grounded-document-explanation","composition":"original-structured-document-observation/1","utteranceSource":s.source,"operandSources":roots,"sourceCoverageComplete":false,"externalEffectsAuthorized":false});s.answers=json!({"status":if visual_created{"original-native-document-created"}else{"source-grounded-original-structured-document-observation"},"actualStructuredSourceObservation":reading,"candidate":candidate,"sourceTruthIndependentlyEstablished":false,"actualBoundedExactSourceFastPathUsed":true,"sourceCoverageComplete":false, "publicationAuthorized":false,"externalEffectsAuthorized":false});if unresolved_correspondence{s.answers["objectiveComplete"]=json!(false);s.answers["actualUnresolvedOriginalStructuredSourceObligation"]=json!(true);}s.responses.push(json!({"text":if visual_created{format!("{answer}\nI also created an editable local visual document from the exact selected fields. Open visual.html to inspect the output; the render has not yet been observed.")}else{answer},"basis":"exact-original-structured-document-fields-and-measured-format"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;Ok(true)}
fn structured_answer(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{let mut docs=s.evidence.explanatory_prose_documents()?;let(raw,_)=s.evidence.goal_workflow_sources()?;if let Some(a)=docs.as_array_mut(){for d in raw.as_array().into_iter().flatten().filter(|v|v["sourceKind"]=="reviewed-original-document"){if let Some(t)=d["sourceJson"].as_str().filter(|t|t.trim_start().starts_with('[')){let mut p=d.clone();p["originalText"]=json!(t);a.push(p);}}}match document_structured_observation::read(&docs,&s.text,grant,c){Ok(Some(reading))=>finish_structured(s,reading,grant,c),Ok(None)=>Ok(false),Err(e)if e.starts_with("E_RESOURCE")=>{s.discourse["actualStructuredSourceAcquisitionDeferred"]=json!({"actualOriginalObjectiveSource":s.source,"detail":e,"partialStructuredResultNotAsserted":true});Ok(false)},Err(e)=>Err(e)}}
// A terminal literal excerpt is appropriate only for a clearly requested
// original quotation. Short questions can require causal, modal, temporal,
// counterfactual or cross-document inference just as much as long ones.
fn explicit_literal_excerpt(text:&str)->bool{
 let words=text.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_owned).collect::<Vec<_>>();
 let requested=words.iter().any(|w|matches!(w.as_str(),"quote"|"verbatim"|"excerpt"|"quotation"|"cite"|"citation"|"citer"|"zitat"|"wörtlich"|"zitieren"));
 let inference=words.iter().any(|w|matches!(w.as_str(),"why"|"how"|"because"|"explain"|"mean"|"meaning"|"imply"|"infer"|"compare"|"consequence"|"if"|"unless"|"pourquoi"|"comment"|"expliquer"|"signifie"|"comparer"|"conséquence"|"warum"|"wie"|"bedeutet"|"vergleichen"|"wenn"));
 requested&&!inference
}
fn complex_request(text:&str)->bool{text.split_whitespace().count()>26||text.contains(';')||text.char_indices().filter(|(_,c)|matches!(c,'.'|'?'|'!'|'。'|'？')).count()>1}
pub(super) fn fast_answer(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !s.meaning.is_null(){return Ok(false);}
 if document_scenario_context::correct_first(s,grant,c)?{return Ok(true);}
 let question=s.text.trim_end().ends_with(['?','？']);let eligible=normative_question(&s.text)||explicit_source_question(&s.text)||contextual_source_focus(s)?.is_some();if question&&!eligible{return Ok(false);}
 if structured_answer(s,grant,c)?{return Ok(true);}
 // Compound/contextual source discourse is not a cheap exact excerpt
 // lookup. Its focused semantic continuation is admitted separately and
 // never waits for whole-document interpretation just to yield the first
 // reviewed source passages.
 if !question||complex_request(&s.text)||!explicit_literal_excerpt(&s.text){return Ok(false);}
 let Some(reading)=document_role_relevance::fast(s,grant,c)?else{return Ok(false);};finish_roles(s,reading)
}
/// Fast mixed-source reading is reserved for an explicitly attributed
/// original-document question. A general world-state question, comparison
/// across sources, or compound objective uses the normal semantic path.
/// The recognized leading source-attribution phrase is a grammatical scope
/// operator, not a content keyword or generated answer.
pub(super) fn mixed_source_fast_answer(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !s.meaning.is_null()||!s.text.trim_end().ends_with(['?','？'])||complex_request(&s.text)||!explicit_source_question(&s.text){return Ok(false);}let lower=s.text.trim_start().to_lowercase();let scope=if lower.starts_with("according to "){lower.split_once(',').map(|(scope,_)|scope)}else if lower.starts_with("in "){lower.split_once(',').map(|(scope,_)|scope)}else if lower.starts_with("selon ")||lower.starts_with("d’après ")||lower.starts_with("d'apres ")||lower.starts_with("laut "){lower.split_once(',').map(|(scope,_)|scope)}else{None};
 // A leading attribution must name an original source and one grammatical
 // scope, not combine it with another source or live-world comparator.
 let Some(scope)=scope else{return Ok(false);};let tokens=scope.split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).collect::<BTreeSet<_>>();if tokens.iter().any(|v|matches!(*v,"and"|"or"|"et"|"ou"|"und"|"oder"))||!explicit_source_question(scope){return Ok(false);}fast_answer(s,grant,c)
}
pub(super) fn advance_deferred(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let mut cursor=s.document_semantic_cursor.take().ok_or("E_INTEGRITY: document semantic continuation absent")?;
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 if cursor["stage"]=="interpreting-original-request-scope"{
    if cursor["originalQuestionSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||cursor["originalOwnerSource"]!=s.source{return Err("E_INTEGRITY: preliminary source request changed".into());}
    match document_role_relevance::scoped_discourse(s,grant,c,false,true){
      Ok(Some(plan))=>{s.responses.retain(|row|row["basis"]!="deferred-source-provisional-evidence");if !begin_deferred_plan(s,plan,grant,c)?{return Err("E_INTEGRITY: original semantic source plan failed admission".into());}s.total_work=s.total_work.saturating_add(1);return Ok(());},
      Ok(None)=>{s.responses.retain(|row|row["basis"]!="deferred-source-provisional-evidence");s.answers=Value::Null;s.meaning=Value::Null;s.evidence.restore_eager_document_scope();s.phase="evidence-acquire".into();s.blocker=Value::Null;s.total_work=s.total_work.saturating_add(1);return Ok(());},
      Err(error)=>{s.document_semantic_cursor=Some(cursor);return Err(error);}
    }
 }
 let result=(||->Result<Option<Value>,String>{
   if cursor["schema"]!="asterion.control.deferred-original-document-semantic-reading/1"||cursor["originalQuestionSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||cursor["originalOwnerSource"]!=s.source{return Err("E_INTEGRITY: document semantic continuation scope changed".into());}
   let mut next=cursor["next"].as_u64().ok_or("E_INTEGRITY: source semantic continuation position")? as usize;
   // The continuation already owns its exact immutable clause receipts.
   // Move the existing JSON values into the local indexed cache instead
   // of cloning/deserializing that entire document proof on every quantum.
   let total=cursor["plan"]["deferredOriginalSemanticAcquisitionPlan"].as_array().ok_or("E_INTEGRITY: deferred original source semantic plan")?.len();
   let Some(owned)=cursor["semanticCache"].as_object_mut()else{return Err("E_INTEGRITY: exact source semantic continuation cache".into());};
   let mut cache:BTreeMap<String,Value>=std::mem::take(owned).into_iter().collect();
   // The former one-clause transport boundary serialized and resealed the
   // entire unchanged Interaction even for millisecond cache hits. Keep a
   // renewable work/transition allowance and a short cooperative delivery
   // quantum, but share the admitted local cache across clauses in this slice.
   // Slow acquisition, cancellation, and source withdrawal still stop at the
   // exact next clause, and there is no cap on the total number of clauses.
   let start=std::time::Instant::now();
   let allowance=grant["work"].as_u64().unwrap_or(1).min(grant["transitions"].as_u64().unwrap_or(8)).max(1);
   let mut consumed=0u64;
   loop {
      if next<total&&consumed>0&&(consumed>=allowance||start.elapsed()>=std::time::Duration::from_millis(100)){break;}
      if !s.evidence.source_packet_generation_current(){cursor["semanticCache"]=Value::Object(cache.into_iter().collect());return Err("E_STALE: original source generation changed during deferred interpretation".into());}
      let progress=document_role_relevance::advance_deferred(s,&mut cursor["plan"],next,&mut cache,memory,c);
      match progress {
         Ok(Some(position))=>{
            if position<=next{cursor["semanticCache"]=Value::Object(cache.into_iter().collect());return Err("E_INTEGRITY: deferred source semantic cursor did not advance".into());}
            next=position;consumed+=1;
            s.total_work=s.total_work.saturating_add(1);
            cursor["next"]=json!(next);
         },
         Ok(None)=>{
            let completed=document_role_relevance::complete_deferred(s,cursor["plan"].clone(),&cache,c).map(Some);
            if completed.is_err(){cursor["semanticCache"]=Value::Object(cache.into_iter().collect());}
            return completed;
         },
         Err(error)=>{cursor["semanticCache"]=Value::Object(cache.into_iter().collect());return Err(error);}
      }
   }
   cursor["semanticCache"]=Value::Object(cache.into_iter().collect());
   s.answers=json!({"status":"source-passages-found-semantic-reading-in-progress","actualSelectedSemanticClauseCount":total,"completedSemanticClauseCount":next,"sourceClaimTruthEstablished":false,"externalEffectsAuthorized":false});
   return Ok(None);

 })();
 match result{
   Ok(Some(plan))=>{s.responses.retain(|row|row["basis"]!="deferred-source-provisional-evidence");if !finish_scoped(s,plan,grant,c)?{return Err("E_INTEGRITY: completed original source plan lost coverage".into());}Ok(())},
   Ok(None)=>{s.document_semantic_cursor=Some(cursor);Ok(())},
   Err(e)=>{s.document_semantic_cursor=Some(cursor);Err(e)}
 }
}
/// Admit an explicitly source-scoped explanatory/read-only objective without
/// first acquiring every unrelated sentence of the original document. The
/// learned source contract still has to support the request; an unresolved or
/// operational objective stays on the ordinary acquisition path.
pub(super) fn deferred_source_scope(s:&mut Interaction,grant:&Value,c:&AtomicBool,allow_preliminary:bool)->Result<bool,String>{
 if document_scenario_context::correct_first(s,grant,c)?{return Ok(true);}
 if !s.meaning.is_null()||!s.text.trim_end().ends_with(['?','？'])||explicit_literal_excerpt(&s.text)||!(explicit_source_question(&s.text)||normative_question(&s.text)||contextual_source_focus(s)?.is_some()){return Ok(false);}
 // A possible original record table is not ordinary prose. When its
 // simple exact source reader did not answer the whole request, let the
 // existing native objective/source proof agenda consider the actual
 // structured row graph instead of committing to a prose-only plan.
 if verified_structured_document_form_candidate(s)?{return Ok(false);}
 if allow_preliminary{
  if let Some(plan)=document_role_relevance::initial_literal_scope(s,c)?{
    s.document_preliminary_scope_attempted=true;provisional_scope_preview(s,&plan);
    s.document_semantic_cursor=Some(json!({"schema":"asterion.control.deferred-original-document-semantic-reading/1","stage":"interpreting-original-request-scope","originalQuestionSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalOwnerSource":s.source,"plan":plan,"next":0,"semanticCache":{}}));
    s.answers=json!({"status":"source-passages-found-semantic-reading-in-progress","originalSpeechIntentStillUnresolved":true,"completedSemanticClauseCount":0,"sourceClaimTruthEstablished":false,"externalEffectsAuthorized":false});
    s.phase="document-semantic-pending".into();s.blocker=Value::Null;return Ok(true);
  }
 }
 let Some(plan)=document_role_relevance::scoped_discourse(s,grant,c,false,true)?else{return Ok(false);};
 begin_deferred_plan(s,plan,grant,c)
}
fn provisional_scope_preview(s:&mut Interaction,plan:&Value){
 let mut seen=BTreeSet::new();let mut excerpts=Vec::new();
for facet in plan["actualRequestFacets"].as_array().into_iter().flatten(){
  if let Some(row)=facet["actualRelevantOriginalSources"].as_array().and_then(|a|a.first()){
    let source=&row["actualOriginalSourceWitness"];let id=json!([row["sourceRoot"],source["exactOriginalByteSpan"]]).to_string();
    if seen.insert(id){if let Some(text)=source["exactOriginalText"].as_str(){excerpts.push(format!("• {text}"));}}
  }
}
let intro=match s.language.as_str(){"fr"=>"J’ai retrouvé ces passages originaux pertinents. L’analyse des conditions et des relations entre les sources continue.","de"=>"Diese relevanten Originalpassagen habe ich gefunden. Die Untersuchung ihrer Bedingungen und Beziehungen läuft noch.","ja"=>"関連する原文を確認しました。条件と関係の分析は続けています。",_=>"I found these relevant original source passages. I am still checking their conditions and relationships."};
if !excerpts.is_empty(){s.responses.retain(|row|row["basis"]!="deferred-source-provisional-evidence");s.responses.push(json!({"text":format!("{intro}\n{}",excerpts.join("\n")),"basis":"deferred-source-provisional-evidence","finalAnswerEstablished":false}));}
}
fn begin_deferred_plan(s:&mut Interaction,plan:Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if plan["deferredOriginalSemanticAcquisitionPlan"].as_array().is_some_and(|rows|!rows.is_empty()){
      let count=plan["deferredOriginalSemanticAcquisitionPlan"].as_array().unwrap().len();
      provisional_scope_preview(s,&plan);
      s.document_semantic_cursor=Some(json!({"schema":"asterion.control.deferred-original-document-semantic-reading/1","originalQuestionSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalOwnerSource":s.source,"plan":plan,"next":0,"semanticCache":{}}));
      s.answers=json!({"status":"source-passages-found-semantic-reading-in-progress","actualSelectedSemanticClauseCount":count,"completedSemanticClauseCount":0,"sourceClaimTruthEstablished":false,"externalEffectsAuthorized":false});
      s.phase="document-semantic-pending".into();s.blocker=Value::Null;return Ok(true);
   }return finish_scoped(s,plan,grant,c);
}
pub(super) fn answer(s:&mut Interaction,grant:&Value,c:&AtomicBool,require_normative:bool)->Result<bool,String>{if document_scenario_context::correct_first(s,grant,c)?{return Ok(true);}answer_mode(s,grant,c,require_normative,false)}
pub(super) fn answer_scoped_question(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{answer_mode(s,grant,c,false,true)}
fn answer_mode(s:&mut Interaction,grant:&Value,c:&AtomicBool,require_normative:bool,forced_question:bool)->Result<bool,String>{
 if !s.meaning.is_null(){return Ok(false);}if visual_document_information_hierarchy::answer(s,grant,c)?{return Ok(true);}if require_normative&&!forced_question&&dialogue::document_context_resume_first(s,grant,c)?{return Ok(true);}let question=forced_question||s.text.trim_end().ends_with(['?','？']);let eligible=normative_question(&s.text)||explicit_source_question(&s.text)||contextual_source_focus(s)?.is_some();if question&&require_normative&&!eligible{return Ok(false);}
 if structured_answer(s,grant,c)?{return Ok(true);}
 if !question||forced_question||complex_request(&s.text)||!explicit_literal_excerpt(&s.text){if let Some(plan)=document_role_relevance::scoped_discourse(s,grant,c,forced_question,!forced_question)?{
   return begin_deferred_plan(s,plan,grant,c);
 }if !question{return Ok(false);}}
 if let Some(reading)=document_role_relevance::analyze(s,grant,c)?{if finish_roles(s,reading)?{return Ok(true);}}
 let documents=s.evidence.explanatory_prose_documents()?;if documents.as_array().is_none_or(Vec::is_empty){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20);
 let mut excerpts=Vec::new();let mut deferred_excerpts=Vec::new();let mut excerpt_bytes=0u64;for doc in documents.as_array().into_iter().flatten(){
    let Some(source)=doc["originalText"].as_str()else{continue;};
    if doc["sourceSha256"]!=asterion_store::persistence::hash(source.as_bytes())||doc["originalSourceSelected"]!=true||doc["externalEffectsAuthorized"]!=false{continue;}
    if let Some(reading)=language::focused_original_document_excerpts(source,&s.text,memory,c)?{
       for p in reading["actualOriginalPassages"].as_array().into_iter().flatten(){let mut p=p.clone();p["sourceRoot"]=doc["sourceId"].clone();p["sourceSha256"]=doc["sourceSha256"].clone();p["sourceScopeDigest"]=doc["sourceScopeDigest"].clone();let bytes=super::json_wire_extent(&p).saturating_mul(4);if excerpt_bytes.saturating_add(bytes)<=memory/8{excerpt_bytes=excerpt_bytes.saturating_add(bytes);excerpts.push(p);}else{deferred_excerpts.push(json!({"sourceRoot":doc["sourceId"],"exactOriginalByteSpan":p["exactOriginalByteSpan"],"minimumAdditionalWorkingBytes":bytes}));}}
       for p in reading["actualRelevantOriginalPassagesDeferred"].as_array().into_iter().flatten(){let mut p=p.clone();p["sourceRoot"]=doc["sourceId"].clone();deferred_excerpts.push(p);}
    }
 }
 if excerpts.is_empty(){return Ok(false);}
 excerpts.sort_by(|a,b|b["retrievalWitness"]["actualRetrievalScore"].as_f64().unwrap_or(0.).total_cmp(&a["retrievalWitness"]["actualRetrievalScore"].as_f64().unwrap_or(0.)));
 let roots=excerpts.iter().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 let terms=s.text.split(|c:char|!c.is_alphanumeric()).filter(|w|w.len()>2).map(str::to_lowercase).collect::<BTreeSet<_>>();remember_source_scope(s,&roots,&terms)?;
 let source_text=excerpts.iter().filter_map(|r|r["exactOriginalText"].as_str()).map(|v|format!("• {}",v)).collect::<Vec<_>>().join("\n");
 let reply=format!("The relevant passages in your selected source are:\n{}\nThese are the source's requirements or statements. I haven't established an independent implementation outcome from them.",source_text);
 s.meaning=json!({"act":"source-grounded-document-explanation","composition":"exact-relevant-original-document-passages/1","utteranceSource":s.source,"operandSources":roots,"sourceCoverageComplete":false,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-grounded-original-document-excerpts","actualOriginalPassages":excerpts,"actualRelevantOriginalPassagesDeferred":deferred_excerpts,"sourceTruthIndependentlyEstablished":false,"sourceCoverageComplete":false,"semanticProofEstablished":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":reply,"basis":"actual-original-source-passage-retrieval"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;Ok(true)
}
