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
fn exact_receipt(sources:&Value,receipt:&Value)->bool{
 let Some((a,b))=receipt["exactOriginalClauseByteSpan"][0].as_u64().zip(receipt["exactOriginalClauseByteSpan"][1].as_u64())else{return false;};
 let Some(raw)=receipt["exactOriginalClauseText"].as_str()else{return false;};
 let read=&receipt["actualIndependentNativeSemanticReading"];
 receipt["exactOriginalClauseSha256"]==asterion_store::persistence::hash(raw.as_bytes())&&receipt["sourceMeaningState"]=="conditional-native-reading"&&receipt["externalEffectsAuthorized"]==false&&read["externalEffectsAuthorized"]==false&&read["actualSource"]==receipt["actualOriginalSourceRoot"]&&read["meaning"]["act"]=="assert"&&sources.as_array().into_iter().flatten().any(|d|d["sourceId"]==receipt["actualOriginalSourceRoot"]&&d["sourceSha256"]==receipt["actualOriginalSourceSha256"]&&d["sourceScopeDigest"]==receipt["actualOriginalSourceScopeDigest"]&&d["originalText"].as_str().and_then(|v|v.get(a as usize..b as usize))==Some(raw))
}
fn within(row:&Value,receipt:&Value)->bool{
 let w=&row["actualOriginalSourceWitness"];
 let scope=w["exactOriginalByteSpan"][0].as_u64().zip(w["exactOriginalByteSpan"][1].as_u64());
 let clause=receipt["exactOriginalClauseByteSpan"][0].as_u64().zip(receipt["exactOriginalClauseByteSpan"][1].as_u64());
 row["sourceRoot"]==receipt["actualOriginalSourceRoot"]&&w["actualSelectedSourceSha256"]==receipt["actualOriginalSourceSha256"]&&w["actualSourceScopeDigest"]==receipt["actualOriginalSourceScopeDigest"]&&scope.zip(clause).is_some_and(|((a,b),(x,y))|a<=x&&x<y&&y<=b)
}
struct Reading{atom:Atom,pins:Vec<Value>,facets:BTreeSet<usize>,actual_shared:BTreeSet<String>}
pub(super) fn interpret(s:&Interaction,plan:&Value,grant:&Value,c:&AtomicBool)->Result<(Value,Vec<String>),String>{
 let docs=s.evidence.explanatory_prose_documents()?;let mut assertions=BTreeMap::<String,Reading>::new();let mut qualified=0u64;let mut bounded=false;
 let mut work=grant["work"].as_u64().unwrap_or(4096)/16;let bytes=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/1024;
 let Some(facets)=plan["actualRequestFacets"].as_array()else{return Ok((Value::Null,vec![]));};
 // All currently revalidated readings supply counterevidence, including
 // earlier still-admitted source clauses not selected for this question.
 for receipt in plan["actualSourceDiscourseComposition"]["revalidatedOriginalClauseReceipts"].as_array().into_iter().flatten(){
  stop(c)?;if work==0{bounded=true;break;}work-=1;if !exact_receipt(&docs,receipt){continue;}qualified+=1;
  for raw in receipt["actualIndependentNativeSemanticReading"]["meaning"]["atoms"].as_array().into_iter().flatten(){
   let Ok(atom)=decode::<Atom>(raw,"source-attributed ordinary response")else{continue;};if atom.validate(true).is_err(){continue;}let key=atom.key();let at=atom_terms(&atom);
   let entry=assertions.entry(key).or_insert_with(||Reading{atom,pins:vec![],facets:BTreeSet::new(),actual_shared:BTreeSet::new()});
   let source_pin=pin(receipt);if !entry.pins.contains(&source_pin){entry.pins.push(source_pin);}
   for(facet_index,facet)in facets.iter().enumerate(){if work==0{bounded=true;break;}work-=1;
    let terms=facet["queryEvidenceTerms"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(text_terms).collect::<BTreeSet<_>>();
    let mut matched=at.intersection(&terms).cloned().collect::<BTreeSet<_>>();
    for candidate in facet["actualRelevantOriginalSources"].as_array().into_iter().flatten().filter(|v|within(v,receipt)){
     // Independently acquired interlingual candidates permit relevance,
     // not identity. Exact native grounded atom is always retained.
     let cross=candidate["conditionalInterlingualOrPriorTopicMatches"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(text_terms).collect::<BTreeSet<_>>();
     matched.extend(at.intersection(&cross).cloned());
     if !matched.is_empty(){entry.facets.insert(facet_index);entry.actual_shared.extend(matched.iter().cloned());}
    }
   }
  }
 }
 let mut rows=Vec::new();let mut statements=Vec::new();let mut used=0u64;let mut seen=BTreeSet::<String>::new();
 let mut selected=assertions.values().filter(|v|!v.facets.is_empty()).collect::<Vec<_>>();
 selected.sort_by_key(|r|(std::cmp::Reverse(r.facets.len()),std::cmp::Reverse(r.actual_shared.len()),r.atom.key()));
 for row in selected{
  stop(c)?;if work==0{bounded=true;break;}work-=1;
  let opposite=assertions.get(&row.atom.opposite().key());
  let candidate=json!({"actualSourceAttributedAtom":row.atom,"actualExactNativeSourceProofPins":row.pins,"actualRelevantRequestFacetIndices":row.facets,"actualSharedNativeContentTerms":row.actual_shared,"actualContrarySourceProofPins":opposite.map(|r|&r.pins),"sourceMeaningIsConditional":true,"requestFulfillmentEstablished":false,"worldTruthEstablished":false});
  let extent=crate::cognition::workspace::serialized_extent(&candidate)?;if used.saturating_add(extent)>bytes{bounded=true;break;}used+=extent;rows.push(candidate);
  if opposite.is_some()&&!seen.insert(row.atom.opposite().key()){continue;}
  let partial=row.atom.predicate=="source_attributed_scoped_clause";let realized=if partial{super::super::source_document_attributed_scope::surface_clause_interpretation(row.atom.arguments.get(1).unwrap_or(&Value::Null),&s.language)}else{dialogue::realize_document_conclusion(s,&json!(row.atom),grant,c)?};let Some(realized)=realized else{continue;};if !seen.insert(row.atom.key()){continue;}
  let statement=if partial{realized}else{match (s.language.as_str(),opposite.is_some()){
   ("fr",true)=>format!("Les sources présentent des lectures contradictoires sur ce point : {realized}"),
   ("de",true)=>format!("Die Quellen widersprechen sich zu diesem Punkt: {realized}"),
   ("ja",true)=>format!("この点について資料の解釈に矛盾があります：{realized}"),
   (_,true)=>format!("The source readings conflict on this point: {realized}"),
   ("fr",false)=>format!("D’après l’interprétation du passage original : {realized}"),
   ("de",false)=>format!("Nach der Interpretation der Originalpassage: {realized}"),
   ("ja",false)=>format!("原資料の記述の解釈では：{realized}"),
   (_,false)=>format!("The source passage indicates: {realized}"),
  }};if used.saturating_add(statement.len()as u64)>bytes{bounded=true;break;}used+=statement.len()as u64;statements.push(statement);
 }
 Ok((json!({"schema":"asterion.control.source-attributed-ordinary-semantic-response/1","actualIndependentNativeAssertionReceiptCount":qualified,"actualAttributedResponseRelations":rows,"actualResourceExtentIncomplete":bounded,"sourceClaimTruthIndependentlyEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false}),statements))
}
