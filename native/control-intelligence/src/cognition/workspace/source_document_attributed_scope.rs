//! General source-scoped clause evidence when complete whole-sentence truth
//! cannot yet be derived. Independently agreeing original dependency-role
//! alternatives establish a conditional interpretation of a source statement,
//! not a new world fact, physical observation, or flattened modal assertion.
use super::*;
const PREDICATE:&str="source_attributed_scoped_clause";
fn span(v:&Value,text:&str)->Option<(usize,usize)>{let a=v["originalSpan"][0].as_u64().and_then(|n|usize::try_from(n).ok())?;let b=v["originalSpan"][1].as_u64().and_then(|n|usize::try_from(n).ok())?;(a<b&&text.get(a..b)==v["originalText"].as_str()).then_some((a,b))}
fn pin(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn scoped(model:&control_language_structure::StructureModel,text:&str,graph:&Value)->Result<BTreeMap<(usize,usize),Value>,String>{
 let scope=control_language_structure::conceptual_roles::structural_scope(model,graph,text,0)?;let mut nodes=BTreeMap::<u64,&Value>::new();for t in scope["originalSourceTokens"].as_array().into_iter().flatten(){let Some(id)=t["tokenId"].as_u64()else{continue;};if span(t,text).is_some(){nodes.insert(id,t);}}
 let mut clauses=BTreeMap::new();for clause in scope["clauses"].as_array().into_iter().flatten(){let predicate=&clause["predicate"];let Some((a,b))=span(predicate,text)else{continue;};let Some(cid)=clause["clauseTokenId"].as_u64()else{continue;};let Some(surface)=text.get(a..b)else{continue;};let mut roles=Vec::new();
  for role in clause["argumentRoleWitnesses"].as_array().into_iter().flatten(){let head=&role["actualRoleHead"];let Some((ha,hb))=span(head,text)else{continue;};let Some(label)=head["predictedDependencyRole"].as_str()else{continue;};let mut original=role["sourceRoleScopeTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter_map(|id|nodes.get(&id)).filter_map(|t|span(t,text)).collect::<Vec<_>>();original.sort_unstable();original.dedup();if original.is_empty(){original.push((ha,hb));}let exact=original.iter().filter_map(|&(a,b)|text.get(a..b)).collect::<Vec<_>>().join(" ");if exact.is_empty(){continue;}
   let numeric=role["sourceRoleScopeTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter_map(|id|nodes.get(&id)).filter(|n|n["predictedPartOfSpeech"]=="NUM").filter_map(|n|{let (a,b)=span(n,text)?;let raw=text.get(a..b)?;let normalized=raw.replace('−',"-");let v=normalized.parse::<f64>().ok()?;v.is_finite().then(||json!({"actualOriginalNumericTokenSpan":[a,b],"actualOriginalNumericToken":raw,"conditionalNumericLiteralValue":v,"unitOrOperatorNotInferred":true}))}).collect::<Vec<_>>();
   roles.push(json!({"role":label,"actualOriginalRoleHeadSpan":[ha,hb],"actualOriginalRoleHeadText":text[ha..hb],"actualOriginalRoleTokenSpans":original,"actualOriginalRolePhrase":exact,"actualOriginalRoleNumericLiterals":numeric,"actualEmbeddedClauseRole":role["independentEmbeddedClause"],"sourceParticipantIdentityEstablished":false}));}
  if !roles.iter().any(|r|r["role"].as_str().is_some_and(|s|matches!(s.split(':').next().unwrap_or(""),"nsubj"|"obj"|"iobj"|"obl"|"csubj"))){continue;}roles.sort_by_key(|r|(r["actualOriginalRoleHeadSpan"][0].as_u64().unwrap_or(u64::MAX),r["role"].to_string()));
  let mut operators=Vec::new();for q in clause["localOperatorWitnesses"].as_array().into_iter().flatten(){let original=&q["originalOperator"];if let Some(sp)=span(original,text){operators.push(json!({"actualOriginalOperatorSpan":sp,"actualOriginalOperatorText":text[sp.0..sp.1],"candidateOperatorFamilies":q["candidateOperatorFamilies"],"scopeKindCandidate":q["scopeKindCandidate"]}));}}
  let mut markers=Vec::new();for m in clause["originalClauseMarkers"].as_array().into_iter().flatten(){if let Some(sp)=span(&m["originalMarker"],text){markers.push(json!({"actualOriginalMarkerSpan":sp,"actualOriginalMarkerText":text[sp.0..sp.1],"candidateOperatorMeanings":m["candidateOperatorMeanings"],"actualOriginalMarkerModifierWitnesses":m["originalMarkerModifiers"]}));}}
  let mut edges=Vec::new();for edge in scope["scopeEdges"].as_array().into_iter().flatten().filter(|e|e["childClauseTokenId"]==cid||e["parentClauseTokenId"]==cid){let side=if edge["childClauseTokenId"]==cid{"parent"}else{"child"};let other=if side=="parent"{edge["parentClauseTokenId"].as_u64()}else{edge["childClauseTokenId"].as_u64()};if let Some(other)=other.and_then(|id|nodes.get(&id)).and_then(|v|span(v,text)){edges.push(json!({"relatedScopeSide":side,"actualRelatedOriginalPredicateSpan":other,"actualRelatedOriginalPredicateText":text[other.0..other.1],"actualPredictedAttachment":edge["actualPredictedAttachment"],"actualSourceOperatorMarkers":edge["originalOperatorMarkers"],"logicalCausalRelationEstablished":false}));}}
  let mut owned=clause["ownedSourceTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter_map(|id|nodes.get(&id)).filter_map(|t|span(t,text)).collect::<Vec<_>>();owned.push((a,b));owned.sort_unstable();owned.dedup();let start=owned.first().map(|p|p.0).unwrap_or(a);let end=owned.last().map(|p|p.1).unwrap_or(b);let mut lemmas=model.semantic.as_ref().map(|m|m.lemmas(surface)).unwrap_or_default();lemmas.sort();lemmas.dedup();let body=json!({"schema":"asterion.control.original-attributed-clause-meaning/1","actualSourceLanguage":model.language,"actualOriginalPredicateSpan":[a,b],"actualOriginalPredicateSurface":surface,"actualOriginalPredicateLemmaCandidates":lemmas,"actualOriginalRoleWitnesses":roles,"actualOriginalLocalOperatorWitnesses":operators,"actualOriginalClauseMarkers":markers,"actualOriginalRelatedClauseScopes":edges,"actualOriginalOwnedSourceTokenSpans":owned,"actualOriginalClauseInterval":[start,end],"actualOriginalIndependentSubject":clause["hasIndependentSubject"],"actualSourceControllerIdentityNotAssumed":true,"wholeSentenceTruthEstablished":false,"conditionalOrModalScopeNotFlattened":true});clauses.insert((a,b),body);
 }Ok(clauses)
}
/// Preserve actual agreement at the role level rather than requiring identical
/// entire-sentence parses. A role common to all represented scope readings
/// remains useful in an unfamiliar document even when another participant,
/// negation, modal scope or clause attachment is unresolved. The competing
/// variants remain attached to that source evidence, never discarded.
fn shared_scope_reading(base:&Value,variants:&[Value])->Option<Value>{
 let mut body=base.clone();let mut competing=BTreeMap::new();
 for field in ["actualOriginalRoleWitnesses","actualOriginalLocalOperatorWitnesses","actualOriginalClauseMarkers","actualOriginalRelatedClauseScopes","actualOriginalOwnedSourceTokenSpans"]{
  let original=base[field].as_array()?;let agreed=original.iter().filter(|v|variants.iter().all(|other|other[field].as_array().is_some_and(|rows|rows.contains(*v)))).cloned().collect::<Vec<_>>();
  let mut alternatives=BTreeMap::<String,Value>::new();for v in std::iter::once(base).chain(variants.iter()){let rows=v[field].as_array()?;let differing=rows.iter().filter(|r|!agreed.contains(r)).cloned().collect::<Vec<_>>();let key=serde_json::to_string(&differing).ok()?;alternatives.entry(key).or_insert(json!(differing));}if alternatives.len()>1{competing.insert(field,alternatives.into_values().collect::<Vec<_>>());}
  body[field]=json!(agreed);
 }
 let qualified=body["actualOriginalRoleWitnesses"].as_array()?.iter().any(|r|r["role"].as_str().is_some_and(|s|matches!(s.split(':').next().unwrap_or(""),"nsubj"|"obj"|"iobj"|"obl"|"csubj")));if !qualified{return None;}
 if variants.iter().any(|v|v["actualOriginalIndependentSubject"]!=base["actualOriginalIndependentSubject"]){body["actualOriginalIndependentSubject"]=Value::Null;}
 let min_span=std::iter::once(base).chain(variants.iter()).filter_map(|v|v["actualOriginalClauseInterval"][0].as_u64()).min()?;let max_span=std::iter::once(base).chain(variants.iter()).filter_map(|v|v["actualOriginalClauseInterval"][1].as_u64()).max()?;body["actualOriginalClauseInterval"]=json!([min_span,max_span]);
 body["actualCompetingOriginalSourceRoleAndOperatorAlternatives"]=json!(competing);body["actualPartialScopeAgreementNotWholePropositionInterpretation"]=json!(true);body["actualNegationModalityAndClauseAttachmentMayRemainUnresolved"]=json!(true);Some(body)
}
fn exact_structure_identity(graph:&Value)->Result<String,String>{let tokens=graph["tokens"].as_array().ok_or("E_SCOPE: original structural tokens unavailable")?;let native=tokens.iter().map(|t|json!([t["id"],t["byteSpan"],t["tag"],t["head"],t["relation"]])).collect::<Vec<_>>();digest("control.source-clause-exact-native-structure",&json!(native))}
pub(super) fn acquire(text:&str,source:&str,model:&control_language_structure::StructureModel,graph:&Value,lattice:&Value,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if graph["questionPunctuation"]==true||c.load(Ordering::Acquire){return Ok(None);}
 // The greedy parse is just one structural alternative. Do not lose a
 // predicate/argument scope that is absent from it but consistently supported
 // by distinct native dependency alternatives. Deduplicate identical actual
 // token/tag/head/role topologies (different beam scores aren't new support).
 let mut structures=BTreeSet::new();let mut cohorts=BTreeMap::<(usize,usize),BTreeMap<String,(Value,Vec<String>)>>::new();let mut extent=0u64;for current in std::iter::once(graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|h|&h["graph"])){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source scoped clause meaning".into());}let identity=match exact_structure_identity(current){Ok(v)=>v,Err(_)=>continue};if !structures.insert(identity.clone()){continue;}let clauses=match scoped(model,text,current){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>continue};for(k,v)in clauses{let body_pin=digest("control.source-clause-native-role-interpretation",&v)?;let cohort=cohorts.entry(k).or_default();if let Some(row)=cohort.get_mut(&body_pin){row.1.push(identity.clone());}else{let bytes=super::super::engineering::resident_bytes(&v)?.saturating_mul(2);if extent.saturating_add(bytes)>memory/2{return Err(format!("E_RESOURCE: native source clause hypothesis cohort needs {} bytes",extent.saturating_add(bytes).saturating_mul(2)));}extent+=bytes;cohort.insert(body_pin,(v,vec![identity.clone()]));}}}
 let mut atoms=Vec::new();let mut used=extent;for(_key,cohort)in cohorts{let count:usize=cohort.values().map(|r|r.1.len()).sum();let missing=structures.len().saturating_sub(count);if count<2||count<missing{continue;}let mut ranked=cohort.into_values().collect::<Vec<_>>();ranked.sort_by(|a,b|b.1.len().cmp(&a.1.len()).then_with(||a.1.cmp(&b.1)));let (original_body,agreeing)=ranked.remove(0);let competing=ranked.len();let opposing=ranked.iter().map(|r|r.1.len()).sum::<usize>();let proofs=ranked.iter().map(|(v,ids)|json!({"actualCompetingRoleInterpretationSha256":digest("control.source-clause-native-role-interpretation",v).ok(),"actualDistinctNativeStructuralAlternativeIdentities":ids})).collect::<Vec<_>>();let mut body=if competing==0{original_body}else{let variants=ranked.into_iter().map(|r|r.0).collect::<Vec<_>>();let Some(v)=shared_scope_reading(&original_body,&variants)else{continue;};v};body["actualOriginalSentenceSha256"]=json!(pin(text));body["actualOriginalSentenceText"]=json!(text);body["actualNativeStructureRevision"]=json!(model.revision);body["actualAgreeingOriginalStructuralAlternatives"]=json!(agreeing.len());body["actualAgreeingOriginalNativeStructuralIdentities"]=json!(agreeing);body["actualDistinctCompetingOriginalStructuralAlternatives"]=json!(competing);body["actualCompetingOriginalStructuralReadings"]=json!(opposing);body["actualCompetingNativeStructuralIdentityWitnesses"]=json!(proofs);body["actualUnresolvedStructuralAlternatives"]=json!(missing);body["actualNoCompetingAdmittedSourceRoleAlternative"]=json!(competing==0);body["actualNativeAlternativeAgreementNotIndependentWorldCorroboration"]=json!(true);let cost=super::super::engineering::resident_bytes(&body)?.saturating_mul(2);if used.saturating_add(cost)>memory{return Err(format!("E_RESOURCE: native source scoped clause meaning needs {} bytes",used.saturating_add(cost)));}used+=cost;let a=Atom{predicate:PREDICATE.into(),arguments:vec![json!(source),body],negative:false};a.validate(true)?;atoms.push(a);}
 if atoms.is_empty(){return Ok(None);}Ok(Some(json!({"meaning":{"act":"assert","atoms":atoms},"sourceRoleEvidence":{"basis":"actual-agreeing-original-scoped-clause-role-evidence","actualNativeStructureRevision":model.revision,"actualOriginalSentenceSha256":pin(text),"actualWholeOriginalSentenceSemanticInterpretationEstablished":false,"actualDistinctNativeDependencyStructuresConsidered":structures.len(),"allClaimsAreSourceAttributedScopeOnly":true},"actualSource":source,"sharedStructuralInterpreter":true,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false})))
}

/// Render only attributed shared roles, not an accepted logical proposition.
/// Source words remain in their original language when no translation exists.
pub(super) fn surface_clause_interpretation(body:&Value,language:&str)->Option<String>{
 if body["schema"]!="asterion.control.original-attributed-clause-meaning/1"||body["wholeSentenceTruthEstablished"]!=false{return None;}let raw=body["actualOriginalSentenceText"].as_str()?;if body["actualOriginalSentenceSha256"]!=pin(raw){return None;}let (a,b)=(body["actualOriginalClauseInterval"][0].as_u64()?as usize,body["actualOriginalClauseInterval"][1].as_u64()?as usize);let clause=raw.get(a..b)?;let mut labels=Vec::new();for row in body["actualOriginalRoleWitnesses"].as_array()?.iter(){let role=row["role"].as_str()?.split(':').next()?;let word=row["actualOriginalRolePhrase"].as_str()?;let title=match(language,role){("fr","nsubj"|"csubj")=>"sujet",("fr","obj")=>"objet",("fr","iobj")=>"destinataire",("fr",_)=>"rôle associé",("de","nsubj"|"csubj")=>"Subjekt",("de","obj")=>"Objekt",("de","iobj")=>"Empfänger",("de",_)=>"verbundene Rolle",("ja","nsubj"|"csubj")=>"主語",("ja","obj")=>"目的語",("ja",_)=>"関連する役割",(_,"nsubj"|"csubj")=>"subject",(_,"obj")=>"object",(_,"iobj")=>"recipient",_=>"associated role"};labels.push(format!("{title}: {word}"));}if labels.is_empty(){return None;}
 let role_text=labels.join("; ");let partial=body["actualPartialScopeAgreementNotWholePropositionInterpretation"]==true||body["actualUnresolvedStructuralAlternatives"].as_u64().unwrap_or(0)>0;let note=if partial{match language{"fr"=>"La proposition complète et sa portée restent incertaines.","de"=>"Die vollständige Aussage und ihr Geltungsbereich bleiben offen.","ja"=>"命題全体と意味範囲は未確定です。",_=>"The complete proposition and its scope remain unresolved."}}else{match language{"fr"=>"Il s’agit d’une interprétation attribuée au texte, non d’un fait indépendant.","de"=>"Dies ist eine dem Text zugeschriebene Lesart, keine unabhängige Tatsache.","ja"=>"これは原文の解釈であり、独立して確認された事実ではありません。",_=>"This is an attributed source reading, not an independently established fact."}};let intro=match language{"fr"=>"Dans le texte original, les rôles communs de ce passage sont", "de"=>"Im Originaltext sind die gemeinsamen Rollen dieser Passage", "ja"=>"この原文の共通する役割は",_=>"In the original text, the shared roles in this passage are"};Some(format!("{intro} {role_text} (‘{clause}’). {note}"))
}

fn terms(s:&str)->BTreeSet<String>{s.split(|c:char|!c.is_alphanumeric()).filter(|w|w.chars().count()>2).map(str::to_lowercase).filter(|v|!matches!(v.as_str(),"the"|"and"|"for"|"with"|"this"|"that"|"not"|"are"|"was"|"from"|"les"|"des"|"une"|"der"|"die"|"das"|"und")).collect()}
fn words_exact(s:&str)->Vec<String>{s.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect()}
/// A source document's subject/object is not automatically a visible object.
/// Bind only an actually admitted original visual reference label and its
/// own measured attachment; retain the exact document and visual witnesses.
fn current_visual_labels(scene:&Value)->Vec<Value>{let mut labels=Vec::new();for row in scene["actualNativeStructuralGlyphGrounding"]["actualOriginalGlyphStructuralRoleComparisons"].as_array().into_iter().flatten(){let Some(label)=row["actualUniqueConditionalSourceRoleLabel"].as_str()else{continue;};if row["actualCompleteSourceRoleComparison"]!=true||label.is_empty(){continue;}let mut targets=BTreeSet::<String>::new();for relation in row["actualOriginalTargetAttachmentRelations"].as_array().into_iter().flatten().filter_map(Value::as_str){let edge=&scene["relations"][relation];if let Some(to)=edge["to"].as_str(){if scene["occurrences"][to].is_object(){targets.insert(to.into());}}}if targets.len()==1{labels.push(json!({"label":label,"target":targets.iter().next(),"actualOriginalConditionalGlyphRoleWitness":row,"actualPhysicalIdentityEstablished":false}));}}
 for (id,o) in scene["occurrences"].as_object().into_iter().flatten(){if !matches!(o["scope"]["kind"].as_str(),Some("raster"|"artifact"))||super::visual_context_graph::original_source_prose_content(o){continue;}for cue in o["sourceCues"].as_array().into_iter().flatten(){let Some(label)=cue["text"].as_str()else{continue;};let authority=cue["authority"].as_str().unwrap_or("");if !chart_label(o,cue)&&(!super::visual_context_graph::source_cue_can_name(o,cue)||!(authority.contains("glyph")||authority.contains("ocr")||authority.contains("structured")||authority.contains("label"))||authority.contains("model-class")){continue;}labels.push(json!({"label":label,"target":id,"actualOriginalVisualSourceCueWitness":cue,"actualOriginalVisualOccurrenceScope":o["scope"],"actualPhysicalIdentityEstablished":false}));}}
 labels
}
/// Chart category and series identities originate in exact serialized chart
/// text and its independently admitted geometric/legend witnesses. A chart
/// role is a referent in the source, not a physical class. Do not equate it
/// with an unlabeled visual region merely because their words coincide.
fn chart_label(o:&Value,cue:&Value)->bool{
 if o["scope"]["kind"]!="artifact"||cue["authority"]!="exact-selected-serialized-source-text"||cue["sourceFacts"].as_array().is_none_or(Vec::is_empty){return false;}
 let Some(label)=cue["text"].as_str()else{return false;};
 o["sourceAttributes"].as_array().into_iter().flatten().any(|a|{
  let w=match o["observationKind"].as_str(){Some("conditional-original-chart-category-role")=>&a["actualOriginalCategoryTextWitness"],Some("conditional-original-legend-series-role")=>&a["actualOriginalLegendTextWitness"],_=>return false};
  w["actualDecodedSourceText"].as_str()==Some(label)&&w["actualSourceTextElementWitness"]["actualOriginalSourceFragmentSha256"].as_str().is_some_and(|p|p.len()==64)&&a["actualSelectedSourceScopeDigest"].as_str().is_some_and(|p|p.len()==64)
 })
}
fn align_visual_roles(body:&Value,labels:&[Value])->Vec<Value>{let mut out=Vec::new();for role in body["actualOriginalRoleWitnesses"].as_array().into_iter().flatten(){let role_words=words_exact(role["actualOriginalRolePhrase"].as_str().unwrap_or(""));let head_words=words_exact(role["actualOriginalRoleHeadText"].as_str().unwrap_or(""));if role_words.is_empty(){continue;}let mut by_target=BTreeMap::<String,Vec<&Value>>::new();for visual in labels{let Some(label)=visual["label"].as_str()else{continue;};let exact=words_exact(label);if exact.is_empty()||(!head_words.is_empty()&&exact!=head_words&&(!role_words.windows(exact.len()).any(|w|w==exact)))||head_words.is_empty()&&!role_words.windows(exact.len()).any(|w|w==exact){continue;}let Some(target)=visual["target"].as_str()else{continue;};by_target.entry(target.into()).or_default().push(visual);}
 if by_target.is_empty(){continue;}let unique=by_target.len()==1;out.push(json!({"actualOriginalDocumentRole":role,"actualCurrentVisualReferenceAlternatives":by_target,"actualUniqueConditionalOriginalLabelRoleBinding":unique,"actualOriginalDocumentRoleDoesNotAssertPhysicalObjectIdentity":true}));}
 out
}
/// Compare two *bound roles* against an independently observed source
/// edge. Shared wording is a candidate reference, never a proof of the edge.
/// Only a direction-preserving measured edge whose predicate matches a
/// native source predicate can corroborate an unqualified positive relation.
fn joint_visual_roles(body:&Value,bindings:&[Value],scene:&Value,work:&mut u64)->Value{
 let subjects=bindings.iter().filter(|v|v["actualOriginalDocumentRole"]["role"].as_str().is_some_and(|r|r.split(':').next()==Some("nsubj"))).collect::<Vec<_>>();
 let objects=bindings.iter().filter(|v|v["actualOriginalDocumentRole"]["role"].as_str().is_some_and(|r|r.split(':').next()==Some("obj"))).collect::<Vec<_>>();
 let([subject],[object])=(subjects.as_slice(),objects.as_slice())else{return Value::Null;};
 let Some(left)=subject["actualCurrentVisualReferenceAlternatives"].as_object()else{return Value::Null;};let Some(right)=object["actualCurrentVisualReferenceAlternatives"].as_object()else{return Value::Null;};
 let mut predicates=body["actualOriginalPredicateLemmaCandidates"].as_array().into_iter().flatten().filter_map(Value::as_str).map(words_exact).collect::<Vec<_>>();if let Some(surface)=body["actualOriginalPredicateSurface"].as_str(){predicates.push(words_exact(surface));}
 let unqualified=body["actualNoCompetingAdmittedSourceRoleAlternative"]==true&&body["actualUnresolvedStructuralAlternatives"].as_u64()==Some(0)&&body["actualPartialScopeAgreementNotWholePropositionInterpretation"]!=true&&body["actualOriginalIndependentSubject"]==true&&["actualOriginalLocalOperatorWitnesses","actualOriginalClauseMarkers","actualOriginalRelatedClauseScopes"].iter().all(|k|body[*k].as_array().is_some_and(Vec::is_empty));
 let mut supported=Vec::new();let mut alternatives=BTreeSet::new();let mut evaluated=BTreeSet::new();let mut deferred=false;let allowance=*work/4;let mut remaining=allowance;
 for (a,ar) in left{for (b,br) in right{if remaining==0{deferred=true;break;}remaining-=1;if a==b{continue;}let(ao,bo)=(&scene["occurrences"][a],&scene["occurrences"][b]);if !ao.is_object()||!bo.is_object()||ao["scope"]!=bo["scope"]{continue;}alternatives.insert((a.clone(),b.clone()));let mut found=false;
   for (id,r) in scene["relations"].as_object().into_iter().flatten(){if remaining==0{deferred=true;break;}remaining-=1;
    if r["from"]!=*a||r["to"]!=*b||r["status"]!="measured"||r["sourceFacts"].as_array().is_none_or(Vec::is_empty){continue;}
    let Some(pred)=r["relation"].as_str()else{continue;};let phrase=words_exact(pred);if !predicates.contains(&phrase){continue;}found=true;
    supported.push(json!({"actualOriginalDocumentSubjectRole":subject["actualOriginalDocumentRole"],"actualOriginalDocumentObjectRole":object["actualOriginalDocumentRole"],"actualConditionalSelectedVisualSubjectId":a,"actualConditionalSelectedVisualObjectId":b,"actualOriginalSubjectVisualRoleWitnesses":ar,"actualOriginalObjectVisualRoleWitnesses":br,"actualIndependentMeasuredSourceRelationId":id,"actualIndependentMeasuredSourceRelation":r,"actualExactNativePredicateAndObservedRelationAgreement":true,"actualOriginalSourceQualificationPreserved":!unqualified,"actualPhysicalWorldTruthEstablished":false}));
   }
   if found{evaluated.insert((a.clone(),b.clone()));}
 }}
 *work=work.saturating_sub(allowance.saturating_sub(remaining));let unique=unqualified&&!deferred&&evaluated.len()==1&&alternatives.len()==1;
 json!({"actualOriginalSubjectObjectCandidatePairs":alternatives,"actualIndependentlyCorroboratedPairs":evaluated,"actualDistinctSourceRoleRelationWitnesses":supported,"actualOriginalUnqualifiedPredicateReading":unqualified,"conditionalUniqueJointRoleInterpretation":unique,"actualSourceRelationSearchDeferred":deferred,"absenceOfMeasuredRelationNotDisproof":true,"physicalIdentityEstablished":false})
}
/// Read admitted document text-layer records, not OCR guesses or a truncated
/// display cue. The page observer already checked line record hashes against
/// the selected document page geometry. Recheck those identities before
/// handing the original text to the same native reader used for prose.
fn page_text_line(v:&Value)->Option<&str>{
 let r=&v["actualOriginalTextLineRecord"];let text=v["exactOriginalText"].as_str()?;
 if r["text"]!=text||v["actualOriginalTextLineRecordSha256"]!=asterion_store::persistence::hash(&serde_json::to_vec(r).ok()?){return None;}
 let original=r["b"].as_array()?;let normalized=v["actualNormalizedTextGeometry"].as_array()?;
 if original.len()!=4||normalized.len()!=4||original.iter().zip(normalized).any(|(a,b)|a.as_f64().zip(b.as_f64()).is_none_or(|(a,b)|!a.is_finite()||!b.is_finite()||!(0.0..=10000.0).contains(&a)||(a/10000.0-b).abs()>1e-8)){return None;}
 Some(text)
}
struct PageReading { root:String, identity:String, text:String, witness:Value, relevance:usize }
fn original_page_readings(scene:&Value,objective:&str)->Vec<PageReading>{
 let query=terms(objective);let mut rows=Vec::new();let mut seen=BTreeSet::new();
 for(id,o)in scene["occurrences"].as_object().into_iter().flatten(){
  if !matches!(o["observationKind"].as_str(),Some("exact-original-document-text-block"|"exact-original-document-text-line")){continue;}
  let Some(root)=o["sourceRoot"].as_str()else{continue;};
  for a in o["sourceAttributes"].as_array().into_iter().flatten(){
   let (Some(document),Some(page),Some(geometry),Some(fact))=(a["actualOriginalDocumentSha256"].as_str(),a["actualOriginalPageOrdinal"].as_u64(),a["actualOriginalTextGeometrySha256"].as_str(),a["actualOriginalSourceFactId"].as_str())else{continue;};
   if [document,geometry].iter().any(|p|p.len()!=64||!p.bytes().all(|b|b.is_ascii_hexdigit())){continue;}
   let Some(reference)=o["sourceFacts"].as_array().into_iter().flatten().find(|r|r["sourceRoot"]==root&&r["sourceFactId"]==fact&&r["sourceFactDigest"].as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit())))else{continue;};
   let lines=a["actualExactOriginalTextLineWitnesses"].as_array().map(|r|r.iter().collect::<Vec<_>>()).unwrap_or_else(||vec![&a["actualOriginalTextLineWitness"]]);
   let Some(texts)=lines.iter().map(|r|page_text_line(r)).collect::<Option<Vec<_>>>()else{continue;};
   if texts.is_empty(){continue;}
   // Adjacent original text-layer lines may constitute one sentence. Every
   // derived UTF-8 interval belongs to this reconstructed line copy only.
   let original=texts.join("\n");let mut start=0usize;let mut intervals=Vec::new();
   for(i,ch)in original.char_indices(){let end=i+ch.len_utf8();if matches!(ch,'.'|'?'|'!'|';')&&original[end..].chars().next().is_none_or(char::is_whitespace){intervals.push((start,end));start=end;}}
   if start<original.len(){intervals.push((start,original.len()));}
   for (start,end) in intervals{
    let Some(segment)=original.get(start..end)else{continue;};let trimmed=segment.trim();if trimmed.is_empty()||trimmed.len()>2048||trimmed.split_whitespace().count()<3{continue;}
    let offset=start+segment.len()-segment.trim_start().len();let end=offset+trimmed.len();let source_pin=pin(trimmed);
    let relevance=terms(trimmed).intersection(&query).count();
    let mut witnesses=Vec::new();let mut line_start=0;for(line,value)in lines.iter().zip(&texts){let line_end=line_start+value.len();if line_start<end&&offset<line_end{witnesses.push(json!({"actualOriginalPageLineWitness":line,"actualLocalLineCopyIntersection":[offset.max(line_start)-line_start,end.min(line_end)-line_start]}));}line_start=line_end.saturating_add(1);}
    if witnesses.is_empty(){continue;}let identity=pin(&json!([root,document,page,geometry,&witnesses,source_pin]).to_string());if !seen.insert(identity.clone()){continue;}
    rows.push(PageReading{root:root.into(),identity,text:trimmed.into(),relevance,witness:json!({"actualSourceRoot":root,"actualOriginalDocumentSha256":document,"actualOriginalPageOrdinal":page,"actualOriginalTextGeometrySha256":geometry,"actualOriginalSourceOccurrenceId":id,"actualOriginalSourceFactId":fact,"actualOriginalSourceFactReference":reference,"actualExactOriginalPageTextLayerWitnesses":witnesses,"actualOriginalClauseReadingUnitSha256":source_pin,"actualExactSourceClauseRevalidated":true,"originalDocumentPdfByteSpanEstablished":false,"exactGlyphSpanEstablished":false})});
   }
  }
 }
 rows.sort_by(|a,b|b.relevance.cmp(&a.relevance).then(a.identity.cmp(&b.identity)));rows
}
/// The complete native source relation reader may return an actual signed
/// source proposition instead of a partial scope atom. Adapt its own exact
/// role/token witnesses to the shared clause representation rather than
/// discarding the more complete reading. Never infer roles from the atom's
/// rendered labels alone or invent original token positions.
/// A serialized prose span has a different authority from a PDF text
/// layer. Reopen the already-selected immutable body and verify its exact
/// original UTF-8 byte interval; never use a truncated scene display cue.
fn selected_prose_readings(s:&Interaction,scene:&Value)->Result<Vec<PageReading>,String>{
 let documents=s.evidence.explanatory_document_refs()?;let mut rows=Vec::new();let mut seen=BTreeSet::new();let query=terms(&s.text);
 for(id,o)in scene["occurrences"].as_object().into_iter().flatten(){
  if o["observationKind"]!="exact-selected-original-prose-span"||o["scope"]["kind"]!="artifact"{continue;}
  let Some(root)=o["sourceRoot"].as_str()else{continue;};
  for reference in o["sourceFacts"].as_array().into_iter().flatten(){
   let(Some(sha),Some(scope),Some(fragment))=(reference["sourceArtifactSha256"].as_str(),reference["sourceSelectedScopeDigest"].as_str(),reference["sourceByteSpanDigest"].as_str())else{continue;};if reference["sourceRoot"]!=root{continue;}
   let Some((_,_,_,source))=documents.iter().find(|(r,p,d,_)|*r==root&&*p==sha&&d==scope)else{continue;};
   let(Some(lo),Some(hi))=(reference["sourceByteSpan"][0].as_u64().and_then(|n|usize::try_from(n).ok()),reference["sourceByteSpan"][1].as_u64().and_then(|n|usize::try_from(n).ok()))else{continue;};
   let Some(span)=source.get(lo..hi)else{continue;};if pin(span)!=fragment{continue;}let mut start=0;
   let mut intervals=Vec::new();for(i,ch)in span.char_indices(){let end=i+ch.len_utf8();if matches!(ch,'.'|'?'|'!'|';')&&span[end..].chars().next().is_none_or(char::is_whitespace){intervals.push((start,end));start=end;}}if start<span.len(){intervals.push((start,span.len()));}
   for(a,b)in intervals{let raw=&span[a..b];let text=raw.trim();if text.len()>2048||text.split_whitespace().count()<3{continue;}let from=lo+a+raw.len()-raw.trim_start().len();let to=from+text.len();if source.get(from..to)!=Some(text){continue;}
    let identity=pin(&json!([root,sha,scope,from,to,pin(text)]).to_string());if !seen.insert(identity.clone()){continue;}
    rows.push(PageReading{root:root.into(),identity,text:text.into(),relevance:terms(text).intersection(&query).count(),witness:json!({"actualSourceRoot":root,"actualOriginalDocumentSha256":sha,"actualOriginalDocumentSegmentSpan":[from,to],"actualOriginalDocumentSegmentSha256":pin(text),"actualOriginalSourceOccurrenceId":id,"actualOriginalSelectedArtifactSpanReference":reference,"actualSelectedSourceScopeDigest":scope,"actualExactSourceClauseRevalidated":true})});
   }
  }
 }Ok(rows)
}
fn exact_relation_clause(reading:&Value,text:&str)->Option<Value>{
 let evidence=&reading["sourceRoleEvidence"];if evidence["basis"]!="open-original-native-predicate-and-complete-nominal-role-agreement/1"||evidence["actualOriginalSentenceSha256"]!=pin(text)||reading["meaning"]["act"]!="assert"{return None;}
 let [atom]=reading["meaning"]["atoms"].as_array()?.as_slice()else{return None;};
 let witness=&evidence["actualOriginalRoleWitness"];if witness["actualCompleteOriginalSourceTokenCoverage"]!=true{return None;}
 let predicate=witness["actualOriginalPredicateSpan"].as_array()?;let [a,b]=predicate.as_slice()else{return None;};let (a,b)=(usize::try_from(a.as_u64()?).ok()?,usize::try_from(b.as_u64()?).ok()?);if text.get(a..b)!=witness["actualOriginalPredicateSurface"].as_str(){return None;}
 let mut roles=Vec::new();for role in witness["actualOriginalSubjectObjectRoles"].as_array()?{
  let head=&role["actualRoleHeadSourceToken"];let role_span=role["actualOriginalNominalRoleSpan"].as_array()?;let [a,b]=role_span.as_slice()else{return None;};let (a,b)=(usize::try_from(a.as_u64()?).ok()?,usize::try_from(b.as_u64()?).ok()?);
  let raw=text.get(a..b)?;if role["actualOriginalRoleText"]!=raw{return None;}
  let spans=role["actualOriginalRoleTokenSpans"].as_array()?;if spans.is_empty()||spans.iter().any(|v|v[0].as_u64().zip(v[1].as_u64()).is_none_or(|(lo,hi)|lo<a as u64||hi>b as u64||lo>=hi||text.get(lo as usize..hi as usize).is_none())){return None;}
  roles.push(json!({"role":role["actualOriginalDependencyRole"],"actualOriginalRoleHeadSpan":head["byteSpan"],"actualOriginalRoleHeadText":head["surface"],"actualOriginalRoleTokenSpans":spans,"actualOriginalRolePhrase":raw,"actualOriginalRoleNumericLiterals":role["actualOriginalRoleNumericLiterals"],"actualEmbeddedClauseRole":false,"sourceParticipantIdentityEstablished":false}));
 }
 if roles.len()!=2{return None;}
 let qualified=evidence["actualUnresolvedStructuralHypotheses"].as_u64()==Some(0)&&evidence["actualAgreeingStructuralHypotheses"].as_u64().unwrap_or(0)>0;
 Some(json!({"schema":"asterion.control.original-attributed-clause-meaning/1","actualOriginalSentenceText":text,"actualOriginalSentenceSha256":pin(text),"actualSourceLanguage":evidence["actualNativeStructureLanguage"],"actualNativeStructureRevision":evidence["actualNativeStructureRevision"],"actualOriginalPredicateSpan":[a,b],"actualOriginalPredicateSurface":witness["actualOriginalPredicateSurface"],"actualOriginalPredicateLemmaCandidates":witness["actualNativeSourceLemmaCandidates"],"actualOriginalRoleWitnesses":roles,"actualOriginalLocalOperatorWitnesses":witness["actualOriginalLocalPolarityWitnesses"],"actualOriginalClauseMarkers":[],"actualOriginalRelatedClauseScopes":[],"actualOriginalClauseInterval":[0,text.len()],"actualOriginalIndependentSubject":true,"actualOriginalCompleteNativeSourceAtom":atom,"actualOriginalSourceExplicitNegative":atom["negative"],"actualNoCompetingAdmittedSourceRoleAlternative":qualified,"actualUnresolvedStructuralAlternatives":evidence["actualUnresolvedStructuralHypotheses"],"actualPartialScopeAgreementNotWholePropositionInterpretation":!qualified,"actualNativeAlternativeAgreementNotIndependentWorldCorroboration":true,"wholeSentenceTruthEstablished":false,"conditionalOrModalScopeNotFlattened":true}))
}
fn add_page_clauses(s:&Interaction,scene:&Value,labels:&[Value],rows:&mut Vec<(Value,BTreeSet<String>)>,work:&mut u64,used:&mut u64,admitted:u64,matcher:&mut Option<super::super::source_native_goal_role_relevance::Matcher>,c:&AtomicBool)->Result<(),String>{
 let memory=admitted/16;let reader_memory=admitted/2;let reserve=*work/3;
 let mut candidates=original_page_readings(scene,&s.text);candidates.extend(selected_prose_readings(s,scene)?);for page in &mut candidates{let words=words_exact(&page.text);let localized=labels.iter().filter_map(|v|v["label"].as_str()).map(words_exact).filter(|v|!v.is_empty()&&words.windows(v.len()).any(|w|w==v.as_slice())).collect::<BTreeSet<_>>().len();page.relevance=page.relevance.saturating_mul(4).saturating_add(localized);}candidates.sort_by(|a,b|b.relevance.cmp(&a.relevance).then(a.identity.cmp(&b.identity)));for page in candidates{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native document page role reading".into());}
  if *work<=reserve{break;}*work-=1;
  let cost=(page.text.chars().count()as u64).saturating_mul(16).saturating_add(256);
  let reading=if let Some(cached)=super::cached_original_document_reading(&page.text,&page.root,&s.model,reader_memory){cached}
   else if page.relevance>0&&work.saturating_sub(reserve)>=cost&&reader_memory>=control_language_structure::embedded::required_memory(){*work-=cost;match super::document_open_reading(&page.text,&page.root,&s.model,None,false,reader_memory,c){Ok(r)=>r,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None}}
   else{continue;};
  let Some(reading)=reading else{continue;};
  let mut bodies=reading["meaning"]["atoms"].as_array().into_iter().flatten().filter(|atom|atom["predicate"]==PREDICATE&&atom["negative"]!=true&&atom["arguments"][0]==page.root).map(|atom|atom["arguments"][1].clone()).collect::<Vec<_>>();if bodies.is_empty(){if let Some(body)=exact_relation_clause(&reading,&page.text){bodies.push(body);}}
  for body in &bodies{
   if body["actualOriginalSentenceText"]!=page.text||body["actualOriginalSentenceSha256"]!=pin(&page.text)||surface_clause_interpretation(body,&s.language).is_none(){continue;}
   let mut vocabulary=terms(body["actualOriginalPredicateSurface"].as_str().unwrap_or(""));for role in body["actualOriginalRoleWitnesses"].as_array().into_iter().flatten(){vocabulary.extend(terms(role["actualOriginalRolePhrase"].as_str().unwrap_or("")));}
   let identity=pin(&json!([page.identity,body]).to_string());let native=if let Some(m)=matcher.as_mut(){match m.attributed_clause(body,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_UNSUPPORTED")=>None,Err(e)=>return Err(e)}}else{None};
   let bindings=align_visual_roles(body,labels);let joint=joint_visual_roles(body,&bindings,scene,work);let row=json!({"actualSourceReferenceClause":body,"actualOriginalDocumentClauseWitness":page.witness,"actualSourceClauseReadingIdentity":identity,"actualOriginalSourceFactId":page.witness["actualOriginalSourceFactId"],"actualOriginalPageObservationFactId":page.witness["actualOriginalSourceFactId"],"actualJointOriginalGoalAndSourceLexicalConceptEvidence":native,"actualIndependentDocumentAndVisualRoleBindings":bindings,"actualJointOriginalDocumentVisualRoleRelation":joint,"actualDocumentPredicateMayConditionallyExplainBoundRoles":body["actualOriginalPredicateSurface"],"actualCurrentVisualStateEstablishedByDocument":false});
   let bytes=super::super::engineering::resident_bytes(&row)?.saturating_mul(2);if used.saturating_add(bytes)>memory{return Ok(());}*used+=bytes;rows.push((row,vocabulary));
  }
 }Ok(())
}
// A numeric comparison is an independent computation, not a textual
// paraphrase of either source. Admit only original source-scoped binary
// relational predicates with a directly attached original numeric object,
// a unique subject reference, and the same independently printed unit.
// The algebra is shared across documents and calibrated measurement types.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
enum NumericRelation{Greater,GreaterEqual,Less,LessEqual,Equal}
impl NumericRelation{
 fn from_name(name:&str)->Option<Self>{Some(match name.trim().to_lowercase().as_str(){
  "greater_than"|"greater than"|"exceed"|"exceeds"|"surpass"|"surpasses"|"dépasser"|"dépasse"|"übersteigen"|"übersteigt"|">"=>Self::Greater,
  "at_least"|"at least"|"greater_or_equal"|">="|"≥"=>Self::GreaterEqual,
  "less_than"|"less than"|"<"=>Self::Less,
  "at_most"|"at most"|"less_or_equal"|"<="|"≤"=>Self::LessEqual,
  "equal_to"|"equal"|"equals"|"égaler"|"égale"|"gleichen"|"gleicht"|"="=>Self::Equal,_=>return None})}
 fn symbol(self)->&'static str{match self{Self::Greater=>">",Self::GreaterEqual=>">=",Self::Less=>"<",Self::LessEqual=>"<=",Self::Equal=>"="}}
 fn evaluate(self,lower:f64,upper:f64,target:f64)->Option<bool>{match self{
  Self::Greater=>if lower>target{Some(true)}else if upper<=target{Some(false)}else{None},
  Self::GreaterEqual=>if lower>=target{Some(true)}else if upper<target{Some(false)}else{None},
  Self::Less=>if upper<target{Some(true)}else if lower>=target{Some(false)}else{None},
  Self::LessEqual=>if upper<=target{Some(true)}else if lower>target{Some(false)}else{None},
  // A decimal source reading's compatibility is not evidence of exact
  // equality even if the binary floating point representation coincides.
  Self::Equal=>if target<lower||target>upper{Some(false)}else{None}
 }}
}
fn numeric_operator(body:&Value)->Option<NumericRelation>{
 let names=body["actualOriginalPredicateLemmaCandidates"].as_array().into_iter().flatten().filter_map(Value::as_str).chain(body["actualOriginalPredicateSurface"].as_str()).chain(body["actualOriginalCompleteNativeSourceAtom"]["predicate"].as_str());
 let found=names.filter_map(NumericRelation::from_name).collect::<BTreeSet<_>>();if found.len()!=1{return None;}found.into_iter().next()
}
fn quantity_literal(body:&Value,role:&Value,unit:&str)->Option<(f64,Value)>{
 let originals=role["actualOriginalRoleNumericLiterals"].as_array()?;let [number]=originals.as_slice()else{return None;};
 let raw=body["actualOriginalSentenceText"].as_str()?;let a=usize::try_from(number["actualOriginalNumericTokenSpan"][0].as_u64()?).ok()?;let b=usize::try_from(number["actualOriginalNumericTokenSpan"][1].as_u64()?).ok()?;
 let literal=raw.get(a..b)?;if number["actualOriginalNumericToken"]!=literal{return None;}
 let value=literal.replace('−',"-").parse::<f64>().ok()?;if !value.is_finite()||number["conditionalNumericLiteralValue"].as_f64()!=Some(value){return None;}
 let spans=role["actualOriginalRoleTokenSpans"].as_array()?;let mut parts=Vec::<(usize,usize)>::new();for span in spans{let lo=usize::try_from(span[0].as_u64()?).ok()?;let hi=usize::try_from(span[1].as_u64()?).ok()?;if lo>=hi||raw.get(lo..hi).is_none(){return None;}parts.push((lo,hi));}
 parts.sort_unstable();if !parts.contains(&(a,b))||parts.first()?.0!=a||parts.windows(2).any(|p|p[0].1>p[1].0||raw.get(p[0].1..p[1].0).is_none_or(|s|!s.chars().all(char::is_whitespace))){return None;}
 let end=parts.last()?.1;let suffix=raw.get(b..end)?.trim();
 // Exact case matters for units such as mW/MW. Do not infer a rate,
 // convert an unspecified dimension, or attach a neighboring numeral.
 if unit.is_empty()||suffix!=unit{return None;}
 Some((value,json!({"actualOriginalNumericLiteralWitness":number,"actualOriginalUnitText":suffix,"actualOriginalUnitLocalTextInterval":[b,end],"actualOriginalRoleWitness":role,"actualExactPrintedUnitAgreement":true})))
}
fn quantitative_relation(row:&Value,measurement:&Value)->Option<Value>{
 let body=&row["actualSourceReferenceClause"];let operator=numeric_operator(body)?;
 if body["actualOriginalIndependentSubject"]!=true||body["actualNoCompetingAdmittedSourceRoleAlternative"]!=true||body["actualUnresolvedStructuralAlternatives"].as_u64()!=Some(0)||body["actualPartialScopeAgreementNotWholePropositionInterpretation"]==true||body["actualOriginalClauseMarkers"].as_array().is_none_or(|v|!v.is_empty())||body["actualOriginalRelatedClauseScopes"].as_array().is_none_or(|v|!v.is_empty()){return None;}
 let negative=body["actualOriginalSourceExplicitNegative"]==true;
 if body["actualOriginalLocalOperatorWitnesses"].as_array().is_none_or(|v|if negative{v.len()!=1||body["actualOriginalCompleteNativeSourceAtom"]["negative"]!=true}else{!v.is_empty()}){return None;}
 let roles=body["actualOriginalRoleWitnesses"].as_array()?;let subjects=roles.iter().filter(|v|v["role"].as_str().is_some_and(|r|r.split(':').next()==Some("nsubj"))).collect::<Vec<_>>();let objects=roles.iter().filter(|v|v["role"].as_str().is_some_and(|r|r.split(':').next()==Some("obj"))).collect::<Vec<_>>();let([subject],[object])=(subjects.as_slice(),objects.as_slice())else{return None;};
 let bindings=row["actualIndependentDocumentAndVisualRoleBindings"].as_array()?;let bindings=bindings.iter().filter(|r|r["actualOriginalDocumentRole"]==**subject&&r["actualUniqueConditionalOriginalLabelRoleBinding"]==true).collect::<Vec<_>>();let [binding]=bindings.as_slice()else{return None;};let targets=binding["actualCurrentVisualReferenceAlternatives"].as_object()?;if targets.len()!=1{return None;}let (target,_)=targets.iter().next()?;
 let measurement_ids=measurement["actualSourceOccurrenceIds"].as_array()?;if !measurement_ids.iter().any(|id|id.as_str()==Some(target.as_str())){return None;}
 let measure=&measurement["actualOriginalSourceMeasurementWitness"];let axis=&measure["actualOriginalCalibrationAxis"];let printed=axis["sourceAttributes"].as_array()?.iter().find_map(|a|a["actualOriginalAxisCalibration"]["actualOriginalPrintedUnit"].as_str())?;let unit=measurement["actualMeasurementUnit"].as_str()?;
 if printed!=unit||measure["actualOriginalSourceRelation"]["sourceRelation"]!="source-conditional-segment-calibrated-magnitude"||measure["actualOriginalSourceRelation"]["sourceFacts"].as_array().is_none_or(Vec::is_empty)||measure["actualOriginalCalibrationAxis"]["sourceFacts"].as_array().is_none_or(Vec::is_empty){return None;}
 let (target_value,literal)=quantity_literal(body,object,unit)?;let interval=measurement["actualDerivedMeasurementInterval"].as_array()?;let [a,b]=interval.as_slice()else{return None;};let (lo,hi)=(a.as_f64()?,b.as_f64()?);if !lo.is_finite()||!hi.is_finite()||lo>hi{return None;}
 let original=measure["actualConservativeSourceValueInterval"].as_array()?;if original!=interval{return None;}
 // Preserve both measurement bounds and outward numerical margin error.
 let guard=f64::EPSILON*(lo.abs()+hi.abs()+target_value.abs()+1.0)*4.0;let lower=lo-target_value-guard;let upper=hi-target_value+guard;if ![lower,upper,guard].iter().all(|v|v.is_finite()){return None;}
 let state=operator.evaluate(lo-guard,hi+guard,target_value).map(|p|if negative{!p}else{p});
 let status=match state{Some(true)=>"supported-by-conditional-calibrated-source-measurement",Some(false)=>"contradicted-by-conditional-calibrated-source-measurement",None=>"unresolved-within-conditional-source-measurement-interval"};
 Some(json!({"actualOriginalDocumentClaimWitness":row["actualOriginalDocumentClauseWitness"],"actualExactOriginalDocumentClause":body,"actualDocumentSubjectOriginalVisualBinding":binding,"actualOriginalSourceMeasurement":measurement,"actualOriginalSourceMeasurementReferent":target,"actualExactOriginalThresholdLiteralAndUnit":literal,"actualThresholdNumericValue":target_value,"actualOriginalConditionalComparisonOperator":operator.symbol(),"actualOriginalExplicitNegativePredicate":negative,"conditionalMeasurementMinusSourceThresholdInterval":[lower,upper],"actualGuardedFloatingPointMarginError":guard,"actualDerivedMarginExpression":"[measurement.lower-threshold-guard, measurement.upper-threshold+guard]","actualMeasurementUnit":unit,"conditionalNumericClaimEvaluation":status,"actualWorldValueOrOwnerAuthorityEstablished":false}))
}
// A half-line/equality constraint over a real quantity. Strict bounds
// stay strict when comparing two independently attributed claims.
type Bound=Option<(f64,bool)>; // true means inclusive
fn constraint_interval(row:&Value)->Option<(Bound,Bound)>{
 let t=row["actualThresholdNumericValue"].as_f64()?;let op=row["actualOriginalConditionalComparisonOperator"].as_str()?;let negative=row["actualOriginalExplicitNegativePredicate"]==true;
 Some(match(op,negative){(">",false)|("<=",true)=>(Some((t,false)),None),(">=",false)|("<",true)=>(Some((t,true)),None),("<",false)|(">=",true)=>(None,Some((t,false))),("<=",false)|(">",true)=>(None,Some((t,true))),("=",false)=>(Some((t,true)),Some((t,true))),_=>return None})
}
fn interval_disjoint(a:(Bound,Bound),b:(Bound,Bound))->bool{
 let separated=|lower:Bound,upper:Bound|lower.zip(upper).is_some_and(|((l,li),(u,ui))|l>u||l==u&&!(li&&ui));
 separated(a.0,b.1)||separated(b.0,a.1)
}
pub(super) struct ContextIndex{rows:Vec<(Value,BTreeSet<String>)>,selected:BTreeSet<String>,work:u64,initial:u64,memory:u64}
impl ContextIndex{
 pub(super) fn new(s:&Interaction,scene:&Value,grant:&Value,c:&AtomicBool)->Result<Self,String>{let mut rows=Vec::new();let mut work=grant["work"].as_u64().unwrap_or(4096);let initial=work;let mut used=0u64;let admitted=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let memory=admitted/16;let labels=current_visual_labels(scene);let mut matcher=if s.knowledge.bases.iter().any(|f|f.atom.predicate==PREDICATE)||scene["occurrences"].as_object().into_iter().flatten().any(|(_,o)|matches!(o["observationKind"].as_str(),Some("exact-original-document-text-block"|"exact-original-document-text-line"|"exact-selected-original-prose-span"))){match super::super::source_native_goal_role_relevance::Matcher::acquire_scoped(&s.text,Some(&s.language),admitted/2,work/2,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_UNSUPPORTED")=>None,Err(e)=>return Err(e)}}else{None};for f in s.knowledge.bases.iter().filter(|f|f.epistemic==Epistemic::Hypothesis&&!f.atom.negative&&f.valid.contains(s.time)&&f.atom.predicate==PREDICATE&&f.atom.arguments.len()==2){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original reference clause context".into());}if work==0{break;}work-=1;let body=&f.atom.arguments[1];let Some(witness)=s.evidence.exact_attributed_document_clause(f)?else{continue;};let mut vocabulary=terms(body["actualOriginalPredicateSurface"].as_str().unwrap_or(""));for role in body["actualOriginalRoleWitnesses"].as_array().into_iter().flatten(){vocabulary.extend(terms(role["actualOriginalRolePhrase"].as_str().unwrap_or("")));}let native=if let Some(m)=matcher.as_mut(){match m.attributed_clause(body,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_UNSUPPORTED")=>None,Err(e)=>return Err(e)}}else{None};let crossmodal=align_visual_roles(body,&labels);let joint=joint_visual_roles(body,&crossmodal,scene,&mut work);let row=json!({"actualSourceReferenceClause":body,"actualOriginalDocumentClauseWitness":witness,"actualOriginalSourceFactId":f.id,"actualJointOriginalGoalAndSourceLexicalConceptEvidence":native,"actualIndependentDocumentAndVisualRoleBindings":crossmodal,"actualJointOriginalDocumentVisualRoleRelation":joint,"actualDocumentPredicateMayConditionallyExplainBoundRoles":body["actualOriginalPredicateSurface"],"actualCurrentVisualStateEstablishedByDocument":false});let bytes=super::super::engineering::resident_bytes(&row)?.saturating_mul(2);if used.saturating_add(bytes)>memory{break;}used+=bytes;rows.push((row,vocabulary));}let spent=matcher.as_ref().map_or(0,|m|m.used());work=work.saturating_sub(spent);add_page_clauses(s,scene,&labels,&mut rows,&mut work,&mut used,admitted,&mut matcher,c)?;work=work.saturating_sub(matcher.as_ref().map_or(0,|m|m.used()).saturating_sub(spent));Ok(Self{rows,selected:BTreeSet::new(),work,initial,memory})}
 pub(super) fn quantitative(&mut self,answer:&Value,language:&str,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
  // The already admitted native measurement obligation supplies exact
  // original calibration/mark receipts. Never compute on an unresolved
  // measurement or treat a document's statement as a measurement.
  if !matches!(answer["actualSourceObligationState"].as_str(),Some("source-qualified"|"conditional-source-joint-binding"))||answer["actualAcquiredObligationKind"]!="source-dimensional-measurement"{return Ok(None);}
  let Some(measurements)=answer["actualOriginalSourceWitnesses"].as_array()else{return Ok(None);};let allowance=self.work/2;let mut remaining=allowance;let mut comparisons=Vec::new();let mut seen=BTreeSet::new();let mut deferred=false;let mut bytes=0u64;
  for (row,_) in &self.rows{for measurement in measurements{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: original multimodal quantitative consequence".into());}if remaining==0{deferred=true;break;}remaining-=1;
   let Some(proof)=quantitative_relation(row,measurement)else{continue;};let identity=pin(&proof.to_string());if seen.contains(&identity){continue;}let cost=super::super::engineering::resident_bytes(&proof)?.saturating_mul(2);if bytes.saturating_add(cost)>self.memory{deferred=true;continue;}bytes+=cost;seen.insert(identity);comparisons.push(proof);
  }}
  self.work=self.work.saturating_sub(allowance.saturating_sub(remaining));if comparisons.is_empty(){return Ok(None);}
  let mut claims=BTreeMap::<String,BTreeSet<&str>>::new();for row in &comparisons{let identity=json!([row["actualOriginalSourceMeasurementReferent"],row["actualOriginalConditionalComparisonOperator"],row["actualOriginalExplicitNegativePredicate"],row["actualThresholdNumericValue"],row["actualMeasurementUnit"]]).to_string();if let Some(state)=row["conditionalNumericClaimEvaluation"].as_str(){claims.entry(identity).or_default().insert(state);}}
  let conflict=claims.values().any(|states|states.contains("supported-by-conditional-calibrated-source-measurement")&&states.contains("contradicted-by-conditional-calibrated-source-measurement"));
  // Distinct constraints may both be relevant but need not conflict.
  // Report source-claim contradictions only on the same measurement
  // referent/scope/unit and with mathematically disjoint allowed intervals.
  let mut contradictions=Vec::new();let contradiction_allowance=self.work/4;let mut contradiction_work=contradiction_allowance;for (i,a) in comparisons.iter().enumerate(){for b in comparisons.iter().skip(i+1){
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source constraint consistency".into());}if contradiction_work==0{deferred=true;break;}contradiction_work-=1;
   if a["actualOriginalSourceMeasurementReferent"]!=b["actualOriginalSourceMeasurementReferent"]||a["actualMeasurementUnit"]!=b["actualMeasurementUnit"]||a["actualOriginalSourceMeasurement"]["actualMeasurementScope"]!=b["actualOriginalSourceMeasurement"]["actualMeasurementScope"]||a["actualOriginalSourceMeasurement"]["actualOriginalSourceMeasurementWitness"]["actualOriginalSourceRelationId"]!=b["actualOriginalSourceMeasurement"]["actualOriginalSourceMeasurementWitness"]["actualOriginalSourceRelationId"]{continue;}
   let Some(a_bound)=constraint_interval(a)else{continue;};let Some(b_bound)=constraint_interval(b)else{continue;};
   if interval_disjoint(a_bound,b_bound){let proof=json!({"actualFirstOriginalDocumentClaimWitness":a["actualOriginalDocumentClaimWitness"],"actualSecondOriginalDocumentClaimWitness":b["actualOriginalDocumentClaimWitness"],"actualFirstExactDocumentConstraint":[a["actualOriginalConditionalComparisonOperator"].clone(),a["actualThresholdNumericValue"].clone(),a["actualOriginalExplicitNegativePredicate"].clone()],"actualSecondExactDocumentConstraint":[b["actualOriginalConditionalComparisonOperator"].clone(),b["actualThresholdNumericValue"].clone(),b["actualOriginalExplicitNegativePredicate"].clone()],"actualSameReferentUnitAndSourceMeasurementScope":true,"actualOriginalAttributedConstraintsMathematicallyDisjoint":true});let cost=super::super::engineering::resident_bytes(&proof)?.saturating_mul(2);if bytes.saturating_add(cost)>self.memory{deferred=true;continue;}bytes+=cost;contradictions.push(proof);}
  }}self.work=self.work.saturating_sub(contradiction_allowance.saturating_sub(contradiction_work));
  let mut parts=Vec::new();for proof in &comparisons{let lo=proof["conditionalMeasurementMinusSourceThresholdInterval"][0].as_f64().unwrap_or_default();let hi=proof["conditionalMeasurementMinusSourceThresholdInterval"][1].as_f64().unwrap_or_default();let unit=proof["actualMeasurementUnit"].as_str().unwrap_or("");let status=proof["conditionalNumericClaimEvaluation"].as_str().unwrap_or("");let conclusion=match(language,status){("fr","supported-by-conditional-calibrated-source-measurement")=>"compatible avec cette comparaison",("fr","contradicted-by-conditional-calibrated-source-measurement")=>"contredit cette comparaison",("fr",_)=>"comparaison indéterminée",(_,"supported-by-conditional-calibrated-source-measurement")=>"supports this comparison",(_,"contradicted-by-conditional-calibrated-source-measurement")=>"contradicts this comparison",_=>"comparison unresolved"};let threshold=proof["actualThresholdNumericValue"].as_f64().unwrap_or_default();parts.push(if language=="fr"{format!("Mesure moins le seuil documentaire de {threshold} {unit}: [{lo:.6}, {hi:.6}] {unit}; {conclusion}.")}else{format!("Measured source value minus the document threshold of {threshold} {unit}: [{lo:.6}, {hi:.6}] {unit}; {conclusion}.")});}
  if conflict||!contradictions.is_empty(){parts.push(if language=="fr"{"Les interprétations concurrentes ne concordent pas.".into()}else{"The competing source comparisons disagree; no single conclusion is established.".into()});}
  if deferred{parts.push(if language=="fr"{"D'autres preuves restent à examiner.".into()}else{"Further source comparisons remain resource-deferred.".into()});}
  Ok(Some((json!({"actualOriginalDocumentVisualQuantitativeComparisons":comparisons,"actualContradictoryOrCompetingSourceComparisonResults":conflict,"actualMutuallyIncompatibleDocumentConstraintWitnesses":contradictions,"actualSourceQuantitativeSearchDeferred":deferred,"actualDerivedConsequenceNotIndependentWorldVerification":true}),parts.join(" "))))
 }
 pub(super) fn consumed(&self)->u64{self.initial.saturating_sub(self.work)}
 pub(super) fn explained(&self)->usize{self.selected.len()}
 pub(super) fn explain(&mut self,objective:&str,objective_span:&Value,language:&str)->Option<(Value,String)>{if self.work==0{return None;}let wanted=terms(objective);let mut ranked=Vec::new();for(i,(r,roles))in self.rows.iter().enumerate(){if self.work==0{break;}self.work-=1;let matched=wanted.intersection(roles).cloned().collect::<Vec<_>>();let source_roles=r["actualJointOriginalGoalAndSourceLexicalConceptEvidence"]["actualOriginalRoleMeaningCandidates"].as_array().into_iter().flatten().filter(|w|{let a=w["actualOriginalGoalRoleSpan"][0].as_u64();let b=w["actualOriginalGoalRoleSpan"][1].as_u64();a.zip(b).zip(objective_span[0].as_u64().zip(objective_span[1].as_u64())).is_some_and(|((a,b),(x,y))|a>=x&&b<=y)}).cloned().collect::<Vec<_>>();let unique=source_roles.iter().map(|w|w["actualOriginalGoalRoleSpan"].to_string()).collect::<BTreeSet<_>>().len();let unambiguous=source_roles.iter().any(|w|w["unambiguousOriginalLexicalConceptAgreement"]==true);if matched.len()>=2||unique>=2||unique>0&&unambiguous{let aligned=usize::from(r["actualJointOriginalDocumentVisualRoleRelation"]["conditionalUniqueJointRoleInterpretation"]==true)+source_roles.iter().filter(|w|w["actualStructurallyAlignedSourceRoleAlternatives"].as_array().is_some_and(|r|r.len()==1)).map(|w|w["actualOriginalGoalRoleSpan"].to_string()).collect::<BTreeSet<_>>().len();ranked.push((std::cmp::Reverse(aligned),std::cmp::Reverse(unique),std::cmp::Reverse(matched.len()),i,matched,source_roles));}}ranked.sort_by(|a,b|a.0.cmp(&b.0).then_with(||a.1.cmp(&b.1)).then_with(||a.2.cmp(&b.2)).then_with(||a.3.cmp(&b.3)));let (_,_,_,i,matched,source_roles)=ranked.into_iter().next()?;let body=&self.rows[i].0["actualSourceReferenceClause"];let identity=self.rows[i].0["actualSourceClauseReadingIdentity"].as_str().or_else(||self.rows[i].0["actualOriginalSourceFactId"].as_str())?.to_owned();if !self.selected.insert(identity){return None;}let raw=body["actualOriginalSentenceText"].as_str()?;let a=body["actualOriginalClauseInterval"][0].as_u64()?as usize;let b=body["actualOriginalClauseInterval"][1].as_u64()?as usize;let original=raw.get(a..b)?;let mut row=self.rows[i].0.clone();row["actualExactObjectiveRoleTerms"]=json!(matched);row["actualExactOriginalObligationRoleConceptWitnesses"]=json!(source_roles);let roles=body["actualOriginalRoleWitnesses"].as_array()?.iter().filter_map(|r|Some(format!("{}: {}",match r["role"].as_str()?.split(':').next().unwrap_or(""){"nsubj"|"csubj"=>"subject","obj"=>"object","iobj"=>"recipient","obl"=>"associated phrase","ccomp"|"xcomp"=>"related clause",_=>"related source role"},r["actualOriginalRolePhrase"].as_str()?))).collect::<Vec<_>>().join("; ");let scoped=body["actualOriginalClauseMarkers"].as_array().is_some_and(|a|!a.is_empty())||body["actualOriginalLocalOperatorWitnesses"].as_array().is_some_and(|a|!a.is_empty())||body["actualOriginalRelatedClauseScopes"].as_array().is_some_and(|a|!a.is_empty());let intro=match language{"fr"=>"Le texte de référence, distinct de l’observation visuelle, décrit", "de"=>"Der Referenztext, getrennt von der visuellen Beobachtung, beschreibt", "ja"=>"視覚的な観察とは別に、参照文書には",_=>"The reference text, separately from the visible source, describes"};let note=if body["actualPartialScopeAgreementNotWholePropositionInterpretation"]==true{match language{"fr"=>"Seuls les rôles communs aux interprétations concurrentes sont établis; la portée exacte reste incertaine.","de"=>"Nur gemeinsame Rollen konkurrierender Lesarten sind belegt; der genaue Geltungsbereich bleibt offen.","ja"=>"複数の解釈に共通する役割のみであり、正確な意味範囲は未確定です。",_=>"Only roles shared by competing source readings are supported; the precise proposition and scope remain uncertain."}}else if scoped{match language{"fr"=>"La qualification ou la condition originale reste en vigueur.","de"=>"Die ursprüngliche Bedingung oder Einschränkung bleibt erhalten.","ja"=>"元の条件や限定はそのまま残ります。",_=>"Its original qualification or condition still applies."}}else{""};let mut connected=Vec::new();for link in row["actualIndependentDocumentAndVisualRoleBindings"].as_array().into_iter().flatten().filter(|v|v["actualUniqueConditionalOriginalLabelRoleBinding"]==true){let Some(label)=link["actualCurrentVisualReferenceAlternatives"].as_object().and_then(|v|v.values().next()).and_then(Value::as_array).and_then(|v|v.first()).and_then(|v|v["label"].as_str())else{continue;};if !connected.contains(&label.to_owned()){connected.push(label.to_owned());}}let alignment=if connected.is_empty(){String::new()}else{match language{"fr"=>format!(" Cela peut relier le texte aux références visibles {} sans établir leur identité physique.",connected.join(", ")),"de"=>format!(" Das kann den Text mit den sichtbaren Referenzen {} verbinden, ohne ihre physische Identität festzustellen.",connected.join(", ")),"ja"=>format!(" これは文書と視覚的な参照 {} を条件付きで結び付けます。",connected.join(", ")),_=>format!(" This conditionally connects the document roles with the visible references {} without establishing an actual physical state change.",connected.join(", "))}};let linked=&row["actualJointOriginalDocumentVisualRoleRelation"];let measured=if linked["conditionalUniqueJointRoleInterpretation"]==true{match language{"fr"=>" La relation mesurée dans la source visuelle corrobore cette lecture conditionnelle.","de"=>" Die gemessene Beziehung in der visuellen Quelle stützt diese bedingte Lesart.","ja"=>" 視覚資料中の測定された関係がこの条件付きの解釈を裏付けます。",_=>" An independently measured relation in the visual source corroborates this conditional reading."}}else{""};Some((row,format!("{intro} ‘{original}’ ({roles}). {note}{alignment}{measured}")))}
}
