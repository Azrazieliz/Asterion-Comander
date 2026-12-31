//! Source-grounded assertions used in an ordinary answer, rather than only
//! returning excerpts. The same independently acquired native relations
//! support every relevant request facet and preserve contradictory readings.
//! This is an attributed interpretation, not a claim of world truth or
//! complete fulfillment of a natural-language request.
use super::*;
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: attributed original source relation interpretation".into())}else{Ok(())}}
fn pin(receipt:&Value)->Value{json!({"actualOriginalSourceRoot":receipt["actualOriginalSourceRoot"],"actualOriginalSourceSha256":receipt["actualOriginalSourceSha256"],"actualOriginalSourceScopeDigest":receipt["actualOriginalSourceScopeDigest"],"exactOriginalClauseByteSpan":receipt["exactOriginalClauseByteSpan"],"exactOriginalClauseSha256":receipt["exactOriginalClauseSha256"]})}
fn text_terms(text:&str)->BTreeSet<String>{text.split(|ch:char|!ch.is_alphanumeric()).filter(|w|w.chars().count()>1).map(str::to_lowercase).collect()}
fn atom_terms(atom:&Atom)->BTreeSet<String>{
 if atom.predicate=="source_attributed_scoped_clause"{let body=&atom.arguments.get(1).unwrap_or(&Value::Null);let mut out=text_terms(body["actualOriginalPredicateSurface"].as_str().unwrap_or(""));for role in body["actualOriginalRoleWitnesses"].as_array().into_iter().flatten(){out.extend(text_terms(role["actualOriginalRolePhrase"].as_str().unwrap_or("")));}return out;}
 let mut out=text_terms(&atom.predicate);let mut pending=atom.arguments.iter().collect::<Vec<_>>();
 while let Some(v)=pending.pop(){match v{Value::String(raw)=>out.extend(text_terms(raw)),Value::Array(a)=>pending.extend(a),Value::Object(o)=>pending.extend(o.values()),_=>{}}}out
}
type SourceKey=(String,String,String);
struct FacetSource{facet:usize,span:(u64,u64),cross:BTreeSet<String>}
fn source_key(v:&Value,root:&str,sha:&str,scope:&str)->Option<SourceKey>{Some((v[root].as_str()?.to_owned(),v[sha].as_str()?.to_owned(),v[scope].as_str()?.to_owned()))}
fn receipt_key(v:&Value)->Option<SourceKey>{source_key(v,"actualOriginalSourceRoot","actualOriginalSourceSha256","actualOriginalSourceScopeDigest")}
fn exact_span(v:&Value)->Option<(u64,u64)>{v["exactOriginalClauseByteSpan"][0].as_u64().zip(v["exactOriginalClauseByteSpan"][1].as_u64()).filter(|(a,b)|a<b)}
fn exact_receipt(sources:&BTreeMap<SourceKey,Vec<&Value>>,receipt:&Value)->bool{
 let Some((a,b))=exact_span(receipt)else{return false;};
 let Some(key)=receipt_key(receipt)else{return false;};
 let Some(raw)=receipt["exactOriginalClauseText"].as_str()else{return false;};
 let read=&receipt["actualIndependentNativeSemanticReading"];
 receipt["exactOriginalClauseSha256"]==asterion_store::persistence::hash(raw.as_bytes())&&receipt["sourceMeaningState"]=="conditional-native-reading"&&receipt["externalEffectsAuthorized"]==false&&read["externalEffectsAuthorized"]==false&&read["actualSource"]==receipt["actualOriginalSourceRoot"]&&read["meaning"]["act"]=="assert"&&sources.get(&key).into_iter().flatten().any(|d|d["originalText"].as_str().and_then(|v|v.get(a as usize..b as usize))==Some(raw))
}
struct Reading{atom:Atom,pins:Vec<Value>,facets:BTreeSet<usize>,actual_shared:BTreeSet<String>}
pub(super) fn interpret(s:&Interaction,plan:&Value,grant:&Value,c:&AtomicBool)->Result<(Value,Vec<String>),String>{
 let docs=s.evidence.explanatory_prose_documents()?;let mut assertions=BTreeMap::<String,Reading>::new();let mut qualified=0u64;let mut bounded=false;
 let mut work=grant["work"].as_u64().unwrap_or(4096)/16;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let bytes=memory.saturating_sub(crate::cognition::workspace::serialized_extent(plan)?.saturating_mul(4))/16;
 let Some(facets)=plan["actualRequestFacets"].as_array()else{return Ok((Value::Null,vec![]));};
 let mut doc_index=BTreeMap::<SourceKey,Vec<&Value>>::new();
 for doc in docs.as_array().into_iter().flatten(){if let Some(key)=source_key(doc,"sourceId","sourceSha256","sourceScopeDigest"){doc_index.entry(key).or_default().push(doc);}}
 let terms=facets.iter().map(|facet|facet["queryEvidenceTerms"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(text_terms).collect::<BTreeSet<_>>()).collect::<Vec<_>>();
 let mut relevant=BTreeMap::<SourceKey,Vec<FacetSource>>::new();let mut indexed_extent=0u64;
 // Build exact document/scope/interval index once. Each acquired clause
 // now considers only facets actually grounded in that original source.
 for(i,facet)in facets.iter().enumerate(){for row in facet["actualRelevantOriginalSources"].as_array().into_iter().flatten(){
  stop(c)?;if work==0{bounded=true;break;}work-=1;let witness=&row["actualOriginalSourceWitness"];
  let (Some(root),Some(sha),Some(scope))=(row["sourceRoot"].as_str(),witness["actualSelectedSourceSha256"].as_str(),witness["actualSourceScopeDigest"].as_str())else{continue;};
  let Some((a,b))=witness["exactOriginalByteSpan"][0].as_u64().zip(witness["exactOriginalByteSpan"][1].as_u64()).filter(|(a,b)|a<b)else{continue;};
  let cross=row["conditionalInterlingualOrPriorTopicMatches"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(text_terms).collect::<BTreeSet<_>>();
  let charge=(root.len()+sha.len()+scope.len())as u64+cross.iter().map(|w|w.len()as u64+64).sum::<u64>()+256;
  if indexed_extent.saturating_add(charge)>bytes{bounded=true;continue;}indexed_extent+=charge;
  relevant.entry((root.into(),sha.into(),scope.into())).or_default().push(FacetSource{facet:i,span:(a,b),cross});
 }}
 let mut assertion_extent=0u64;
 // All currently revalidated readings supply counterevidence, including
 // earlier still-admitted source clauses not selected for this question.
 for receipt in plan["actualSourceDiscourseComposition"]["revalidatedOriginalClauseReceipts"].as_array().into_iter().flatten(){
  stop(c)?;if work==0{bounded=true;break;}work-=1;if !exact_receipt(&doc_index,receipt){continue;}qualified+=1;
  let Some(source)=receipt_key(receipt)else{continue;};let Some((x,y))=exact_span(receipt)else{continue;};
  for raw in receipt["actualIndependentNativeSemanticReading"]["meaning"]["atoms"].as_array().into_iter().flatten(){
   let Ok(atom)=decode::<Atom>(raw,"source-attributed ordinary response")else{continue;};if atom.validate(true).is_err(){continue;}let key=dialogue::attributed_source_atom_key(&atom);let at=atom_terms(&atom);
   let source_pin=pin(receipt);let new_atom=!assertions.contains_key(&key);let new_pin=assertions.get(&key).is_none_or(|entry|!entry.pins.contains(&source_pin));
   let charge=if new_atom{crate::cognition::workspace::serialized_extent(&atom)?.saturating_mul(4).saturating_add(key.len()as u64+256)}else{0};
   let charge=charge.saturating_add(if new_pin{crate::cognition::workspace::serialized_extent(&source_pin)?.saturating_mul(4)}else{0});
   if assertion_extent.saturating_add(charge)>bytes{bounded=true;continue;}assertion_extent+=charge;
   let entry=assertions.entry(key).or_insert_with(||Reading{atom,pins:vec![],facets:BTreeSet::new(),actual_shared:BTreeSet::new()});
   if new_pin{entry.pins.push(source_pin);}
   for facet in relevant.get(&source).into_iter().flatten(){if work==0{bounded=true;break;}work-=1;if !(facet.span.0<=x&&y<=facet.span.1){continue;}
    let mut matched=at.intersection(&terms[facet.facet]).cloned().collect::<BTreeSet<_>>();matched.extend(at.intersection(&facet.cross).cloned());
    if !matched.is_empty(){entry.facets.insert(facet.facet);entry.actual_shared.extend(matched);}
   }
  }
 }
 let evidence_search_complete=!bounded&&plan["actualUnallocatedOriginalSemanticClauseCount"].as_u64().unwrap_or(0)==0&&plan["omittedFacetCount"].as_u64().unwrap_or(0)==0&&plan["actualSourceDiscourseComposition"]["boundedSearchIncomplete"]!=true;let mut rows=Vec::new();let mut statements=Vec::new();let mut used=0u64;let mut seen=BTreeSet::<String>::new();
 let mut selected=assertions.iter().filter(|(_,v)|!v.facets.is_empty()).collect::<Vec<_>>();
 selected.sort_by_key(|(key,r)|(std::cmp::Reverse(r.facets.len()),std::cmp::Reverse(r.actual_shared.len()),(*key).clone()));
 let surface=|row:&Reading|->Result<Option<String>,String>{
  let partial=row.atom.predicate=="source_attributed_scoped_clause";
  let realized=if partial{super::super::source_document_attributed_scope::surface_clause_interpretation(row.atom.arguments.get(1).unwrap_or(&Value::Null),&s.language)}else{dialogue::realize_document_conclusion(s,&json!(row.atom),grant,c)?};
  if realized.is_some(){return Ok(realized);}
  // Preserve the actual attributed contrary passage even if the native
  // surface language realizer cannot yet express its complete meaning.
  for pin in &row.pins{let (Some(key),Some((a,b)))=(receipt_key(pin),exact_span(pin))else{continue;};if let Some(raw)=doc_index.get(&key).into_iter().flatten().find_map(|doc|doc["originalText"].as_str().and_then(|v|v.get(a as usize..b as usize)).filter(|v|pin["exactOriginalClauseSha256"]==asterion_store::persistence::hash(v.as_bytes()))){return Ok(Some(format!("“{raw}”")));}}
  Ok(None)
 };
 for(key,row)in selected{
  stop(c)?;if work==0{bounded=true;break;}work-=1;
  let opposite_key=dialogue::attributed_source_atom_key(&row.atom.opposite());let opposite=assertions.get(&opposite_key);
  let candidate=json!({"actualSourceAttributedAtom":row.atom,"actualExactNativeSourceProofPins":row.pins,"actualRelevantRequestFacetIndices":row.facets,"actualSharedNativeContentTerms":row.actual_shared,"actualContrarySourceProofPins":opposite.map(|r|&r.pins),"actualContrarySourceAtom":opposite.map(|r|&r.atom),"actualCompleteCounterevidenceSearchAmongRevalidatedNativeReadings":evidence_search_complete,"sourceMeaningIsConditional":true,"requestFulfillmentEstablished":false,"worldTruthEstablished":false});
  let extent=crate::cognition::workspace::serialized_extent(&candidate)?;if used.saturating_add(extent)>bytes{bounded=true;break;}used+=extent;rows.push(candidate);
  if seen.contains(key){continue;}
  let Some(realized)=surface(row)?else{continue;};
  let statement=if let Some(other)=opposite{
   if let Some(counter)=surface(other)?{
    // Do not suppress the contrary source's actual content merely because
    // both relations are in the same conflict group.
    seen.insert(opposite_key);
    match s.language.as_str(){
     "fr"=>format!("Les sources présentent des lectures contradictoires : {realized}\nD’autre part : {counter}"),
     "de"=>format!("Die Quellenaussagen widersprechen sich: {realized}\nDemgegenüber: {counter}"),
     "ja"=>format!("資料の記述は矛盾しています：{realized}\n一方：{counter}"),
     _=>format!("The source readings conflict: {realized}\nThe contrary reading is: {counter}"),
    }
   }else{match s.language.as_str(){"fr"=>format!("Une lecture contraire reste à préciser : {realized}"),"de"=>format!("Eine gegenteilige Lesart bleibt noch unbestimmt: {realized}"),"ja"=>format!("反対の記述の解釈は未確定です：{realized}"),_=>format!("A contrary source reading remains unresolved: {realized}")}}
  }else if row.atom.predicate=="source_attributed_scoped_clause"{realized}else{match s.language.as_str(){"fr"=>format!("D’après l’interprétation du passage original : {realized}"),"de"=>format!("Nach der Interpretation der Originalpassage: {realized}"),"ja"=>format!("原資料の記述の解釈では：{realized}"),_=>format!("The source passage indicates: {realized}")}};
  if used.saturating_add(statement.len()as u64)>bytes{bounded=true;break;}used+=statement.len()as u64;seen.insert(key.clone());statements.push(statement);
 }
 if !evidence_search_complete&&!statements.is_empty(){statements.push(match s.language.as_str(){"fr"=>"L’examen des éléments contraires reste incomplet.","de"=>"Die Prüfung auf entgegenstehende Quellen ist noch nicht abgeschlossen.","ja"=>"反対の根拠についての確認はまだ完了していません。",_=>"The search for contrary source evidence is not yet complete."}.into());}
 Ok((json!({"schema":"asterion.control.source-attributed-ordinary-semantic-response/1","actualIndependentNativeAssertionReceiptCount":qualified,"actualAttributedResponseRelations":rows,"actualResourceExtentIncomplete":bounded,"actualCompleteCounterevidenceSearchAmongRevalidatedNativeReadings":evidence_search_complete,"sourceClaimTruthIndependentlyEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false}),statements))
}
