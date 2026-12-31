//! Objective-directed synthesis of original heterogeneous observations.
//! A document's assertion, a typed observation, and a hypothesis retain
//! different epistemic status. General source-role and question facets are
//! derived from the exact current objective; no historical answer is imported.
use super::*;
#[path="research_source_dialogue/argument_network.rs"] mod argument_network;
#[path="research_source_dialogue/structured_inventory.rs"] mod structured_inventory;
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn words(v:&str)->BTreeSet<String>{
 let mut split=String::new();let mut lower=false;
 for ch in v.chars(){if lower&&ch.is_uppercase(){split.push(' ');}split.push(if ch.is_alphanumeric(){ch.to_lowercase().next().unwrap_or(ch)}else{' '});lower=ch.is_lowercase();}
 split.split_whitespace().filter(|w|w.len()>2&&!matches!(*w,"the"|"and"|"for"|"from"|"with"|"what"|"which"|"about"|"these"|"those"|"compare"|"summarize"|"synthesize"|"research"|"sources"|"source"|"documents"|"document"|"evidence"|"findings"|"report"|"overview"|"all"|"everything"|"main"|"key"|"points"|"highlights"|"using"|"please"|"use")).map(str::to_owned).collect()
}
fn stop(c:&AtomicBool)->R<()>{if c.load(std::sync::atomic::Ordering::Acquire){Err("E_CANCELLED: original source synthesis".into())}else{Ok(())}}
#[derive(Clone)]
struct Facet{id:String,text:String,terms:BTreeSet<String>,origin:Value}
fn facets(q:&str,contract:&Value)->Vec<Facet>{
 let mut out=Vec::new();
 for row in contract["candidateObligations"].as_array().into_iter().flatten(){
  let mut terms=BTreeSet::new();let mut literal=Vec::new();
  for arg in row["originalArgumentRoles"].as_array().into_iter().flatten(){
   if let Some(t)=arg["originalText"].as_str(){let set=words(t);if !set.is_empty(){terms.extend(set);literal.push(t);}}
  }
  if let Some(p)=row["originalPredicate"].as_str(){terms.extend(words(p));}
  if terms.is_empty(){continue;}
  let label=if literal.is_empty(){row["originalPredicate"].as_str().unwrap_or(q).to_owned()}else{literal.join(" / ")};
  let origin=json!({"clauseId":row["clauseId"],"predicateSpan":row["predicateSpan"],"sourceSpans":row["sourceSpans"],"originalArgumentRoles":row["originalArgumentRoles"],"attachedModifierHypotheses":row["attachedModifierHypotheses"]});
  out.push(Facet{id:sha(&origin.to_string()),text:label,terms,origin});

 }
 if out.is_empty(){let origin=json!({"literalObjective":q,"exactStructuralFacetAvailable":false});out.push(Facet{id:sha(&origin.to_string()),text:q.to_owned(),terms:words(q),origin});}
 out
}
fn matching(f:&[Facet],terms:&BTreeSet<String>)->Vec<String>{
 f.iter().filter(|x|x.terms.is_empty()||x.terms.intersection(terms).next().is_some()).map(|x|x.id.clone()).collect()
}
fn escape(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn leaf_name(path:&str)->String{path.rsplit('/').find(|p|!p.is_empty()&&!p.bytes().all(|c|c.is_ascii_digit())).unwrap_or("").replace("~1","/").replace("~0","~")}
fn observed_fields(s:&Interaction,facets:&[Facet],out:&mut Vec<Value>,c:&AtomicBool)->R<()>{
 for(source,facts)in observed_relational_dialogue::actual_inputs(s,false){
  for f in facts{
   stop(c)?;if out.len()>=200{break;}
   if f.predicate!="tool_observed_field"{continue;}
   let Some(p)=f.arguments.get(1).and_then(Value::as_str)else{continue;};
   let Some(v)=f.arguments.get(2)else{continue;};
   let mut terms=words(p);if let Some(t)=v.as_str(){if t.len()>1024{continue;}terms.extend(words(t));}
   let coverage=matching(facets,&terms);if coverage.is_empty(){continue;}
   out.push(json!({"kind":"actual-admitted-tool-observation","source":{"sourceId":source.root,"sourceSha256":source.sha,"requestId":source.id,"capability":source.capability},
     "fieldPath":p,"fieldRole":leaf_name(p),"actualObservedValue":v,"valueDigest":sha(&v.to_string()),"actualObservedFactId":f.id,
     "candidateObjectiveFacets":coverage,"sourceTruthIndependentlyEstablished":false,"sameEntityOrUnitAcrossSourcesEstablished":false}));
  }
 }Ok(())
}
fn source_readings(model:&Value,documents:&Value,facets:&[Facet],hints:&BTreeSet<String>,memory:u64,c:&AtomicBool)->R<Vec<Value>>{
 #[derive(Clone)]
 struct Passage<'a>{id:&'a str,pin:&'a str,scope:&'a str,upstream:&'a Value,start:usize,text:&'a str,rank:usize,coverage:Vec<String>,neighbor:Option<(usize,usize)>}
 let mut per_source=BTreeMap::<String,Vec<Passage>>::new();
 for row in documents.as_array().into_iter().flatten(){
  stop(c)?;let id=row["sourceId"].as_str().ok_or("E_EVIDENCE: original synthesis source identity")?;
  let pin=row["sourceSha256"].as_str().ok_or("E_EVIDENCE: original synthesis source bytes")?;
  let scope=row["sourceScopeDigest"].as_str().ok_or("E_EVIDENCE: original synthesis source scope")?;
  let text=row["originalText"].as_str().ok_or("E_EVIDENCE: original synthesis document")?;
  if sha(text)!=pin||row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false{return Err("E_EVIDENCE: exact original synthesis document required".into());}
  let mut passages=Vec::new();let mut start=0;
  for(i,ch)in text.char_indices().chain(std::iter::once((text.len(),'\n'))){
   if !matches!(ch,'.'|'!'|'?'|'\n'){continue;}
   let end=if i<text.len(){i+ch.len_utf8()}else{i};let raw=&text[start..end];let t=raw.trim();let a=start+(raw.len()-raw.trim_start().len());start=end;
   if !(8..=2048).contains(&t.len()){continue;}
   let terms=words(t);let coverage=matching(facets,&terms);
   let objective_rank=facets.iter().map(|f|f.terms.intersection(&terms).count()).sum::<usize>()+coverage.len();
   let rank=objective_rank.saturating_mul(8)+hints.intersection(&terms).count().min(7);
   passages.push(Passage{id,pin,scope,upstream:&row["originalIndependentWitnessSha256s"],start:a,text:t,rank,coverage,neighbor:None});
   if passages.len()>4096{break;}
  }
  // Direct objective witnesses are selected first. A bounded adjacent
  // original context passage can contain antecedents, definitions or an
  // omitted condition; its proximity is not independent topical proof.
  let mut direct=passages.iter().enumerate().filter(|(_,p)|!p.coverage.is_empty()).map(|(i,p)|(i,p.rank,p.start)).collect::<Vec<_>>();
  direct.sort_by_key(|(_,rank,start)|(std::cmp::Reverse(*rank),*start));direct.truncate(6);
  let mut selected=direct.iter().take(4).map(|(i,_,_)|passages[*i].clone()).collect::<Vec<_>>();
  let mut chosen=selected.iter().map(|p|p.start).collect::<BTreeSet<_>>();
  for (i,_,_) in direct.iter().take(4){for adjacent in [i.checked_sub(1),i.checked_add(1)].into_iter().flatten(){
   if selected.len()>=6{break;}let Some(other)=passages.get(adjacent)else{continue;};let gap=if adjacent<*i{passages[*i].start.saturating_sub(other.start+other.text.len())}else{other.start.saturating_sub(passages[*i].start+passages[*i].text.len())};
   if gap>32||!chosen.insert(other.start){continue;}let mut other=other.clone();if other.coverage.is_empty(){other.coverage=passages[*i].coverage.clone();other.neighbor=Some((passages[*i].start,passages[*i].start+passages[*i].text.len()));}selected.push(other);
  }}
  for(i,_,_)in direct{if selected.len()>=6{break;}if chosen.insert(passages[i].start){selected.push(passages[i].clone());}}
  selected.sort_by_key(|p|(p.neighbor.is_some(),std::cmp::Reverse(p.rank),p.start));per_source.insert(id.to_owned(),selected);
 }
 // Interleave distinct source documents, rather than filling the entire
 // reading budget with repetitions from the most verbose source.
 let mut out=Vec::new();
 let mut semantic_budget=if memory>=64<<20{12}else{4};
 for cursor in 0..6{
  for passages in per_source.values(){
   stop(c)?;if out.len()>=32{return Ok(out);}
   let Some(p)=passages.get(cursor)else{continue;};
   let mut row=json!({"kind":"original-author-passage","source":{"sourceId":p.id,"sourceSha256":p.pin,"sourceScopeDigest":p.scope,"originalIndependentWitnessSha256s":p.upstream},
      "sourceSpan":[p.start,p.start+p.text.len()],"originalSpan":p.text,"originalSpanSha256":sha(p.text),
      "candidateObjectiveFacets":p.coverage,"adjacentOriginalContextOfSourceSpan":p.neighbor.map(|(a,b)|json!([a,b])),"adjacentContextProximityNotIndependentGoalRelevance":p.neighbor.is_some(),"claimTruthEstablished":false,"conditionalReading":Value::Null,"atoms":[]});
   if semantic_budget>0{
    semantic_budget-=1;
    match document_open_reading(p.text,p.id,model,None,false,memory,c){
     Ok(Some(meaning))=>{
      let m=&meaning["meaning"];if m["act"]=="rule"{row["conditionalReading"]=m.clone();}else if m["act"]=="assert"{row["atoms"]=m["atoms"].clone();}
      row["sharedOriginalSemanticInterpreterUsed"]=json!(true);
     }
     Err(e) if e.starts_with("E_CANCELLED")=>return Err(e),
     _=>{row["sharedOriginalSemanticInterpreterUsed"]=json!(false);}
    }
   }
   row["unresolvedOriginalPassage"]=json!(row["conditionalReading"].is_null()&&row["atoms"].as_array().is_none_or(Vec::is_empty));
   out.push(row);
  }
 }Ok(out)
}
/// Retain the original typed dependency cone, not only passages with
/// overlapping words. A paraphrased conclusion or an otherwise irrelevant
/// looking antecedent can be the necessary original proof of the question.
fn acquired_readings(result:&Value,facets:&[Facet],native_reading:Option<&Value>,original_source:&Value,c:&AtomicBool)->R<Vec<Value>>{
    type Relation=(String,usize);
    fn relation(v:&Value)->Option<Relation>{
        let a=decode::<Atom>(v,"original source relation retrieval").ok()?;
        a.validate(false).ok()?;Some((a.predicate,a.arguments.len()))
    }
    let leaves=result["actualOriginalDocumentSemanticLeaves"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let descriptors=result["actualOriginalDocumentScopeDescriptors"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let mut source_index=BTreeMap::new();
    for row in descriptors{
        stop(c)?;
        let(Some(root),Some(pin),Some(scope))=(row["sourceId"].as_str(),row["sourceSha256"].as_str(),row["sourceScopeDigest"].as_str())else{continue;};
        if source_index.insert((root,pin,scope),row).is_some(){return Err("E_INTEGRITY: duplicate original semantic research scope".into());}
    }
    // Index both polarities through the same relation signature. This is
    // dependency retrieval, not a proof of equality of source entities.
    // The existing native exact join and certificate replay decide support.
    let mut producers=BTreeMap::<Relation,Vec<usize>>::new();
    let mut direct=BTreeMap::<usize,Vec<String>>::new();
    let mut frontier=BTreeMap::<Relation,BTreeSet<String>>::new();
    let mut wanted=BTreeMap::<Relation,BTreeSet<String>>::new();
    let mut selected=BTreeMap::<usize,BTreeSet<String>>::new();
    let query=native_reading.map(|r|argument_network::original_query_atoms(r,original_source)).unwrap_or_default();
    let query_signatures=query.iter().map(|a|(a.predicate.clone(),a.arguments.len())).collect::<BTreeSet<_>>();
    // Without a qualified clause-to-atom projection, several original
    // facets must not inherit the same generic semantic proof. The exact
    // query still seeds dependency search with an unassigned candidate.
    let query_facets=if facets.len()==1{BTreeSet::from([facets[0].id.clone()])}else{BTreeSet::new()};
    for signature in &query_signatures{frontier.insert(signature.clone(),query_facets.clone());}
    for(i,row)in leaves.iter().enumerate(){
        stop(c)?;
        let Some(text)=row["originalSpan"].as_str()else{continue;};
        let(Some(root),Some(pin),Some(scope))=(row["sourceRoot"].as_str(),row["sourceSha256"].as_str(),row["receiptSha256"].as_str())else{continue;};
        if !source_index.contains_key(&(root,pin,scope)){return Err("E_INTEGRITY: original semantic research leaf scope changed".into());}
        let atom=match row["kind"].as_str(){Some("fact")=>&row["hypothesis"]["atom"],Some("rule")=>&row["hypothesis"]["conclusion"],_=>continue};
        let Some(signature)=relation(atom)else{continue;};
        producers.entry(signature.clone()).or_default().push(i);
        let coverage=matching(facets,&words(text));
        if !coverage.is_empty(){
            direct.insert(i,coverage.clone());
            selected.entry(i).or_default().extend(coverage.iter().cloned());
            frontier.entry(signature).or_default().extend(coverage);
        }
    }
    // Each relation is revisited only when it gains an additional actual
    // original facet. Empty facet sets still activate an exact query cone.
    // Later rules and distant antecedents are not clipped by document order.
    while let Some((signature,facets_for_role))=frontier.pop_first(){
        stop(c)?;
        if wanted.get(&signature).is_some_and(|seen|facets_for_role.is_subset(seen)){continue;}
        let seen=wanted.entry(signature.clone()).or_default();seen.extend(facets_for_role.iter().cloned());
        let propagated=seen.clone();
        for index in producers.get(&signature).into_iter().flatten(){
            stop(c)?;
            selected.entry(*index).or_default().extend(propagated.iter().cloned());
            let row=&leaves[*index];
            if row["kind"]=="rule"{
                for premise in row["hypothesis"]["premises"].as_array().into_iter().flatten(){
                    let Some(dep)=relation(premise)else{continue;};
                    if !wanted.get(&dep).is_some_and(|seen|propagated.is_subset(seen)){
                        frontier.entry(dep).or_default().extend(propagated.iter().cloned());
                    }
                }
            }
        }
    }
    let mut groups=BTreeMap::<String,Value>::new();
    for(i,coverage)in selected{
        stop(c)?;
        let row=&leaves[i];let text=row["originalSpan"].as_str().ok_or("E_INTEGRITY: exact selected semantic source text")?;
        let source=source_index.get(&(row["sourceRoot"].as_str().unwrap(),row["sourceSha256"].as_str().unwrap(),row["receiptSha256"].as_str().unwrap())).ok_or("E_INTEGRITY: exact selected semantic source scope")?;
        let id=sha(&json!([row["sourceRoot"],row["sourceSha256"],row["receiptSha256"],row["sourceSpan"]]).to_string());
        let original_direct=direct.get(&i).cloned().unwrap_or_default();
        let sig=relation(if row["kind"]=="rule"{&row["hypothesis"]["conclusion"]}else{&row["hypothesis"]["atom"]});
        let query_match=sig.as_ref().is_some_and(|v|query_signatures.contains(v));
        let entry=groups.entry(id).or_insert_with(||json!({"kind":"original-author-passage","source":source,"sourceSpan":row["sourceSpan"],
            "originalSpan":text,"originalSpanSha256":sha(text),"candidateObjectiveFacets":[],"actualDirectOriginalLexicalFacetWitnesses":[],
            "actualOriginalNativeQuestionRelationCandidate":false,"actualOriginalSemanticDependencySourceLeafIds":[],
            "actualSemanticRetrievalIsNotProofOrSourceIdentity":true,"claimTruthEstablished":false,"conditionalReading":null,"atoms":[],
            "sharedOriginalSemanticInterpreterUsed":true,"unresolvedOriginalPassage":false}));
        for(k,values)in [("candidateObjectiveFacets",coverage.into_iter().collect::<Vec<_>>()),("actualDirectOriginalLexicalFacetWitnesses",original_direct)]{
            if let Some(out)=entry[k].as_array_mut(){for v in values{let v=json!(v);if !out.contains(&v){out.push(v);}}}
        }
        entry["actualOriginalNativeQuestionRelationCandidate"]=json!(entry["actualOriginalNativeQuestionRelationCandidate"]==true||query_match);
        if let Some(out)=entry["actualOriginalSemanticDependencySourceLeafIds"].as_array_mut(){out.push(row["hypothesis"]["id"].clone());}
        if row["kind"]=="fact"{if let Some(a)=entry["atoms"].as_array_mut(){let v=row["hypothesis"]["atom"].clone();if !a.contains(&v){a.push(v);}}}
        else if row["kind"]=="rule"{entry["conditionalReading"]=json!({"act":"rule","premises":row["hypothesis"]["premises"],"conclusion":row["hypothesis"]["conclusion"]});}
    }
    // Uninterpreted literal source passages remain available to ordinary
    // research; semantic prerequisites were already admitted independently.
    for row in result["actualOriginalDocumentPassages"].as_array().into_iter().flatten(){
        stop(c)?;
        let Some(text)=row["originalSpan"].as_str()else{continue;};let coverage=matching(facets,&words(text));if coverage.is_empty(){continue;}
        let mut sources=descriptors.iter().filter(|r|r["sourceId"]==row["sourceRoot"]&&r["sourceSha256"]==row["sourceSha256"]);
        let Some(source)=sources.next()else{continue;};if sources.next().is_some(){continue;}
        let id=sha(&json!([row["sourceRoot"],row["sourceSha256"],source["sourceScopeDigest"],row["sourceSpan"]]).to_string());
        groups.entry(id).or_insert_with(||json!({"kind":"original-author-passage","source":source,"sourceSpan":row["sourceSpan"],
            "originalSpan":text,"originalSpanSha256":sha(text),"candidateObjectiveFacets":coverage,"claimTruthEstablished":false,
            "conditionalReading":null,"atoms":[],"sharedOriginalSemanticInterpreterUsed":true,"unresolvedOriginalPassage":true}));
    }
    let mut out=groups.into_values().collect::<Vec<_>>();
    out.sort_by_key(|r|(r["unresolvedOriginalPassage"]==true,r["actualOriginalNativeQuestionRelationCandidate"]!=true,
        std::cmp::Reverse(r["candidateObjectiveFacets"].as_array().map(Vec::len).unwrap_or(0)),r["source"]["sourceId"].to_string(),r["sourceSpan"][0].as_u64().unwrap_or(0)));
    Ok(out)
}
fn relation_groups(readings:&[Value])->Vec<Value>{
 let mut groups=BTreeMap::<String,Vec<(&Value,&Value)>>::new();
 for r in readings{
  for a in r["atoms"].as_array().into_iter().flatten(){
   if !a["predicate"].is_string()||!a["arguments"].is_array()||!a["negative"].is_boolean(){continue;}
   let key=json!({"predicate":a["predicate"],"arguments":a["arguments"]}).to_string();
   groups.entry(key).or_default().push((r,a));
  }
 }
 let mut out=Vec::new();for(key,rows)in groups{
  let origin=rows.iter().filter_map(|(r,_)|r["source"]["sourceId"].as_str()).collect::<BTreeSet<_>>();
  let positive=rows.iter().any(|(_,a)|a["negative"]==false);let negative=rows.iter().any(|(_,a)|a["negative"]==true);
  let sources=rows.iter().map(|(r,a)|json!({"source":r["source"],"sourceSpan":r["sourceSpan"],"originalSpan":r["originalSpan"],"negative":a["negative"]})).collect::<Vec<_>>();
  out.push(json!({"exactReadingSignature":serde_json::from_str::<Value>(&key).unwrap_or(Value::Null),
     "relation":if positive&&negative{"opposed-original-readings"}else if origin.len()>1{"repeated-literal-relation-across-sources"}else{"single-source-reading"},
     "originalSourceCount":origin.len(),"actualAttributedReadings":sources,"samePhysicalContextEstablished":false,"sourceIndependenceEstablished":false,"truthEstablished":false}));
 }
 out.sort_by_key(|r|(std::cmp::Reverse(r["relation"]=="opposed-original-readings"),std::cmp::Reverse(r["originalSourceCount"].as_u64().unwrap_or(0))));
 out
}
fn relevant_mechanisms(catalog:&Value,competence:&Value,f:&Facet)->Vec<Value>{
 let mut found=Vec::new();
 for d in catalog["descriptors"].as_array().into_iter().flatten(){
  if d["externalEffectsAuthorized"]!=false||!matches!(d["access"].as_str(),Some("public-source-read"|"local-read")){continue;}
  let description=format!("{} {} {}",d["title"].as_str().unwrap_or(""),d["description"].as_str().unwrap_or(""),d["declaredOutputSchema"]);
  let n=words(&description).intersection(&f.terms).count();if n>0{found.push((n,json!({"capability":d["id"],"revision":d["revision"],"title":d["title"],"actualDeclaredInputSchema":d["inputSchema"],"availableMechanismNotResult":true})));}}
 for d in competence["descriptors"].as_array().into_iter().flatten(){
  let description=format!("{} {} {}",d["alias"],d["originalObjective"],d["outputShape"]);let n=words(&description).intersection(&f.terms).count();
  if n>0{found.push((n,json!({"retainedProjectCompetence":d["alias"],"sourceWorkIdentity":d["sourceWorkIdentity"],"requiresFreshOriginalInput":true,"availableMechanismNotResult":true})));}
 }
 found.sort_by_key(|(n,_)|std::cmp::Reverse(*n));found.into_iter().take(5).map(|(_,r)|r).collect()
}
fn original_content_witnesses(v:&Value)->impl Iterator<Item=&str>{
 std::iter::once(v["sourceSha256"].as_str()).flatten().chain(v["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str)).filter(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit()))
}
fn validate_original_witnesses(v:&Value)->R<()>{
 if v["originalIndependentWitnessSha256s"].is_null(){return Ok(());}let pins=v["originalIndependentWitnessSha256s"].as_array().filter(|a|a.len()<=256).ok_or("E_SCOPE: original research upstream witness extent")?;
 let mut seen=BTreeSet::new();for pin in pins{if !pin.as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit())&&seen.insert(p)){return Err("E_INTEGRITY: original research upstream witness pin".into());}}Ok(())
}
fn method_profile(objective:&str,facets:&[Facet],readings:&[Value],fields:&[Value],coverage:&[Value])->Value{
 let mut schemas=BTreeMap::<String,Value>::new();let mut original_pins=BTreeSet::new();
 for r in readings.iter().chain(fields.iter()){original_pins.extend(original_content_witnesses(&r["source"]).map(str::to_owned));}
 // Actual field roles, scalar types, semantic predicate arity and
 // conditional structure are derived from original observations, not the
 // historical claims or their values. These form transferable read roles.
 for r in fields{
  let typ=match &r["actualObservedValue"]{Value::String(_)=>"string",Value::Bool(_)=>"boolean",Value::Number(n)if n.is_i64()||n.is_u64()=>"integer",Value::Number(_)=>"number",_=>continue};
  let shape=json!({"roleKind":"typed-field","fieldRole":r["fieldRole"],"type":typ});
  schemas.insert(sha(&shape.to_string()),shape);
 }
 for r in readings{
  for a in r["atoms"].as_array().into_iter().flatten().chain(r["conditionalReading"]["conclusion"].as_object().into_iter().map(|_|&r["conditionalReading"]["conclusion"])){
   if let(Some(p),Some(args))=(a["predicate"].as_str(),a["arguments"].as_array()){
    let shape=json!({"roleKind":"attributed-semantic-relation","predicateRole":p,"arity":args.len(),"conditionalRule":!r["conditionalReading"].is_null()});
    schemas.insert(sha(&shape.to_string()),shape);
   }
  }
 }
 let roles=facets.iter().zip(coverage).map(|(f,c)|json!({"queryFacetRole":f.text,"intentTerms":f.terms,"originalObjectiveObligation":f.origin,
     "actualPriorSourceShapeAvailable":c["attributedSemanticPassages"].as_u64().unwrap_or(0)>0||c["actualTypedFieldWitnesses"].as_u64().unwrap_or(0)>0,
     "freshOriginalEvidenceRequired":true})).collect::<Vec<_>>();
 let body=json!({"schema":"asterion.control.portable-source-synthesis-method/1","originalObjective":objective,"originalQueryFacetRoles":roles,
    "actualObservedRoleSchemas":schemas.into_values().take(128).collect::<Vec<_>>(),"originalSourceContentPins":original_pins,
    "dependencyRoles":["interpret-original-objective","acquire-original-sources","read-attributed-claims-and-fields","compare-exact-semantic-signatures","identify-independent-observation-gaps"],
    "observedValuesRetained":false,"historicalAuthorityRetained":false,"independentTransferQualificationEstablished":false});
 json!({"body":body,"digest":sha(&body.to_string())})
}
fn transfer_profile(objective:&str,competence:&Value,current:&Value)->Value{
 let fresh=&current["body"];let pins=fresh["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let fresh_roles=fresh["actualObservedRoleSchemas"].as_array().into_iter().flatten().map(Value::to_string).collect::<BTreeSet<_>>();
 let mut out=Vec::new();
 for(name,method)in competence["methods"].as_object().into_iter().flatten(){
  let b=&method["body"];
  if b["schema"]!="asterion.control.portable-source-synthesis-method/1"||method["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||
   b["observedValuesRetained"]!=false||b["historicalAuthorityRetained"]!=false{continue;}
  let historical=b["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  if pins.is_empty()||historical.is_empty()||!pins.is_disjoint(&historical){continue;}
  let old_roles=b["actualObservedRoleSchemas"].as_array().into_iter().flatten().map(Value::to_string).collect::<BTreeSet<_>>();
  let overlap=old_roles.intersection(&fresh_roles).count();
  let original_terms=words(b["originalObjective"].as_str().unwrap_or(""));let relevance=words(objective).intersection(&original_terms).count();
  if overlap==0&&relevance==0{continue;}
  out.push(json!({"retainedMethod":name,"retainedMethodDigest":method["digest"],"freshOriginalSourceBytesDisjoint":true,
     "literalRoleSchemaOverlap":overlap,"literalObjectiveOverlap":relevance,"freshOriginalRoleSchemas":fresh["actualObservedRoleSchemas"],
     "semanticRoleEquivalenceIndependentlyEstablished":false,"methodOutcomeIndependentlyQualified":false,"historicalValuesOrAuthorityReused":false}));
 }
 out.sort_by_key(|r|(std::cmp::Reverse(r["literalRoleSchemaOverlap"].as_u64().unwrap_or(0)),std::cmp::Reverse(r["literalObjectiveOverlap"].as_u64().unwrap_or(0))));
 json!(out.into_iter().take(6).collect::<Vec<_>>())
}
/// Retained methods can influence bounded reading order only after all
/// current selected source byte identities are disjoint from acquisition.
/// Original-objective coverage remains primary: old role words cannot add
/// an unrelated passage, decide a claim, or substitute a new source value.
fn reading_hints(objective:&str,competence:&Value,original:&Value,docs:&Value,fields:&[Value])->(BTreeSet<String>,Vec<Value>){
 let fresh=original.as_array().into_iter().flatten().chain(docs.as_array().into_iter().flatten()).flat_map(original_content_witnesses)
   .chain(fields.iter().flat_map(|r|original_content_witnesses(&r["source"]))).collect::<BTreeSet<_>>();
 let mut hints=BTreeSet::new();let mut receipts=Vec::new();let intent=words(objective);
 for(name,method)in competence["methods"].as_object().into_iter().flatten(){
  let b=&method["body"];
  if b["schema"]!="asterion.control.portable-source-synthesis-method/1"||method["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||
   b["observedValuesRetained"]!=false||b["historicalAuthorityRetained"]!=false{continue;}
  let historical=b["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  if fresh.is_empty()||historical.is_empty()||!fresh.is_disjoint(&historical){continue;}
  let terms=words(b["originalObjective"].as_str().unwrap_or(""));
  if !intent.is_empty()&&intent.is_disjoint(&terms){continue;}
  let roles=b["actualObservedRoleSchemas"].as_array().into_iter().flatten().flat_map(|r|words(r["fieldRole"].as_str().or_else(||r["predicateRole"].as_str()).unwrap_or(""))).collect::<BTreeSet<_>>();
  if roles.is_empty(){continue;}
  let Some(pin)=competence["methodPins"].as_array().into_iter().flatten().find(|r|r["artifactDigest"]==method["digest"])else{continue;};
  hints.extend(roles.iter().cloned());
  receipts.push(json!({"retainedMethod":name,"retainedMethodDigest":method["digest"],"retainedMethodPin":pin,"freshOriginalSourceByteDisjoint":true,
     "actualTransferredValueFreeRoleTerms":roles,"limitedToRankingOriginalFieldAndRelevantPassageReadOrder":true,"historicalResultUsed":false,"authorizationReused":false}));
 }
 (hints,receipts)
}
fn objective_contract(objective:&str,existing:&Value,memory:u64,c:&AtomicBool)->R<Value>{
 if existing["originalObjective"]==objective{return Ok(existing.clone());}
 let result=(||->R<Value>{
   let language=control_language_structure::language_id_runtime::identify(objective,memory/4).ok();
   if let Some(language)=language.as_ref().and_then(|e|e["bestCandidate"].as_str().filter(|v|matches!(*v,"fr"|"de"|"ja")&&e["relativeSourceEvidenceQualified"]==true&&e["sourceEvidenceQualified"]==true)){
    if let Some(pack)=control_language_structure::multilingual_pack::get(language,memory/2)?{return control_language_structure::objective::source_contract(&pack.model,None,None,objective,memory/2,c);}
   }
   let model=control_language_structure::embedded::model(memory)?;
   let semantic=control_language_structure::embedded_semantic::model(model,memory)?;
   let boundary=control_language_structure::embedded_boundary::model(memory)?;
   control_language_structure::objective::source_contract(model,Some(semantic),Some(boundary),objective,memory,c)
 })();
 match result{Ok(v)=>Ok(v),Err(e)if e.starts_with("E_CANCELLED")=>Err(e),Err(_)=>Ok(Value::Null)}
}
fn build(objective:&str,original_source:&Value,contract:Value,original:&Value,scopes:&Value,docs:&Value,model:&Value,
 catalog:&Value,competence:&Value,mut fields:Vec<Value>,memory:u64,work:u64,structured_done:Option<Value>,acquired:Option<&Value>,original_query_reading:Option<&Value>,c:&AtomicBool)->R<Option<(Value,BTreeSet<String>)>>{
 let facets=facets(objective,&contract);
 for r in original.as_array().into_iter().flatten().chain(docs.as_array().into_iter().flatten()){validate_original_witnesses(r)?;}
 let (hints,mut used_methods)=reading_hints(objective,competence,original,docs,&fields);
 let structured_report=if let Some(report)=structured_done{report}else{
    let rows=original.as_array().map(Vec::as_slice).unwrap_or(&[]);let mut cursor=structured_inventory::Cursor::default();let mut available=work;
    let blocker=structured_inventory::advance(&mut cursor,rows,&facets,&hints,memory/3,&mut available,c)?;
    let report=cursor.report(rows.len(),blocker.unwrap_or(Value::Null));fields.extend(cursor.fields);report
 };
 let readings=if let Some(a)=acquired{acquired_readings(a,&facets,original_query_reading,original_source,c)?}else{source_readings(model,docs,&facets,&hints,memory,c)?};
 if readings.is_empty()&&fields.is_empty(){return Ok(None);}
 // Distinguish a nominated method from one whose role terms actually had
 // a relevant fresh source opportunity under this bounded reading pass.
 let actual_fresh_terms=readings.iter().flat_map(|r|words(r["originalSpan"].as_str().unwrap_or("")))
   .chain(fields.iter().flat_map(|r|words(r["fieldPath"].as_str().unwrap_or("")))).collect::<BTreeSet<_>>();
 used_methods.retain(|r|r["actualTransferredValueFreeRoleTerms"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|w|actual_fresh_terms.contains(w)));
 let groups=relation_groups(&readings);
 let argument=Value::Null; // shared renewable argument proof follows complete source admission
 let mut gaps=Vec::new();let mut corroboration=Vec::new();let mut coverage=Vec::new();
 for f in &facets{
  let matches=|r:&&Value|r["candidateObjectiveFacets"].as_array().is_some_and(|a|a.iter().any(|v|v==&f.id));
  let passages=readings.iter().filter(matches).collect::<Vec<_>>();let observed=fields.iter().filter(matches).collect::<Vec<_>>();
  let roots=passages.iter().chain(observed.iter()).filter_map(|r|r["source"]["sourceId"].as_str()).collect::<BTreeSet<_>>();
  let semantic=passages.iter().filter(|p|p["unresolvedOriginalPassage"]==false).count();
  let unresolved=roots.is_empty()||(semantic==0&&observed.is_empty());
  coverage.push(json!({"facetId":f.id,"originalFacet":f.text,"originalObligation":f.origin,"distinctCandidateSourceRoots":roots,"attributedSemanticPassages":semantic,
      "actualTypedFieldWitnesses":observed.len(),"candidateFacetCoverageOnly":true,"objectiveFulfillmentEstablished":false}));
  if unresolved{gaps.push(json!({"facetId":f.id,"originalFacet":f.text,"nextOriginalResearchObjective":format!("Acquire an independently attributable original source for {} and preserve any conditions, definitions, units and contradictory evidence.",f.text),
     "reason":if roots.is_empty(){"no-relevant-original-witness"}else{"literal-passages-but-no-qualified-semantic-reading"},
     "availableAcquisitionMechanisms":relevant_mechanisms(catalog,competence,f),"additionalSourcesRequired":true,"externalEffectsAuthorized":false}));}
  else if roots.len()==1{corroboration.push(json!({"facetId":f.id,"originalFacet":f.text,"actualOriginalSourceRoots":roots,"reason":"one-attributed-source-is-not-independent-world-corroboration","additionalSourceNeededForIndependentCorroborationNotAttribution":true,"availableAcquisitionMechanisms":relevant_mechanisms(catalog,competence,f),"externalEffectsAuthorized":false}));}
 }
 if structured_report["actualInventoryComplete"]!=true{
    gaps.push(json!({"reason":"selected-original-structured-inventory-not-yet-complete","actualPhysicalGrantBlocker":structured_report["actualPhysicalGrantBlocker"],"nextOriginalResearchObjective":"Continue the same selected original field inventory before deciding whether evidence is absent.","externalEffectsAuthorized":false}));
 }
 let mut roots=BTreeSet::new();for r in readings.iter().chain(fields.iter()){if let Some(root)=r["source"]["sourceId"].as_str(){roots.insert(root.to_owned());}}
 // Portable role graph is a candidate for later independent qualification.
 // No previous values, endpoints or source claims become execution defaults.
 let method=method_profile(objective,&facets,&readings,&fields,&coverage);
 let transfer=transfer_profile(objective,competence,&method);
 let body=json!({"schema":"asterion.control.original-source-research-synthesis/1","originalObjective":objective,"originalObjectiveSource":original_source,
   "sourceObligationContract":contract,"actualStructuredSourceInventory":structured_report,"actualOriginalScopeDescriptions":scopes,"exactOriginalPassages":readings,"actualTypedFieldWitnesses":fields,
   "sourceRelationSynthesis":groups,"sourceConditionalArgumentNetwork":argument,"candidateObjectiveFacetCoverage":coverage,"nextResearchObjectives":gaps,"optionalIndependentCorroborationCandidates":corroboration,"portableMethodCandidate":method,"freshProjectMethodTransfer":transfer,"actualProjectMethodReadingPriorTransfer":used_methods,
   "sourceTruthIndependentlyEstablished":false,"actualObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
 Ok(Some((body,roots)))
}
fn render_minimum_work(body:&Value)->u64{
 let mut count=32u64;
 for key in ["candidateObjectiveFacetCoverage","exactOriginalPassages","actualTypedFieldWitnesses","nextResearchObjectives","sourceRelationSynthesis"]{count=count.saturating_add(body[key].as_array().map_or(0,Vec::len)as u64);}
 for row in body["exactOriginalPassages"].as_array().into_iter().flatten().chain(body["actualTypedFieldWitnesses"].as_array().into_iter().flatten()){count=count.saturating_add(row["candidateObjectiveFacets"].as_array().map_or(0,Vec::len)as u64);}
 for row in body["sourceRelationSynthesis"].as_array().into_iter().flatten(){count=count.saturating_add(row["actualAttributedReadings"].as_array().map_or(0,Vec::len)as u64);}
 count=count.saturating_add(body["sourceConditionalArgumentNetwork"]["paragraphs"].as_array().map_or(0,Vec::len)as u64);let projection=&body["sourceConditionalArgumentNetwork"]["actualOriginalQuestionProjection"];for key in ["actualScopedOriginalQueryResults","actualExplicitGroundOpposition"]{count=count.saturating_add(projection[key].as_array().map_or(0,Vec::len)as u64);}count
}
/// Produce actual original-facet coverage and proof surfaces under a
/// renewable presentation allocation. There is no fixed first-three or
/// first-four evidence ceiling. Original rows not delivered as prose stay
/// addressable, explicitly counted, and are not treated as absent.
fn render(body:&Value,roots:&BTreeSet<String>,memory:u64,work:u64,c:&AtomicBool)->R<(String,Value,u64)>{
 let required=render_minimum_work(body);
 if work<=required{return Err("E_RESOURCE: native research presentation requires renewed work grant".into());}
 let budget=(memory/16).min(work.saturating_sub(required).saturating_mul(64));if budget<512{return Err("E_RESOURCE: native research presentation requires renewed memory grant".into());}
 let mut answer=format!("I examined relevant passages and observed fields from {} distinct original sources.",roots.len());
 let mut covered=BTreeSet::<String>::new();let mut presented=BTreeSet::<String>::new();let mut omitted=BTreeSet::<String>::new();let mut surface_receipts=Vec::new();let mut receipt_bytes=0u64;
 let mut append=|key:String,text:String,facets:Vec<String>|{
    if presented.contains(&key){covered.extend(facets);return;}
    let receipt_extent=(key.len().saturating_add(facets.iter().map(String::len).sum::<usize>()).saturating_add(256))as u64;
    if answer.len().saturating_add(text.len()).saturating_add(384)as u64>budget||receipt_bytes.saturating_add(receipt_extent)>memory/16{omitted.insert(key);return;}
    omitted.remove(&key);presented.insert(key.clone());covered.extend(facets.iter().cloned());answer.push('\n');let lo=answer.len();answer.push_str(&text);let hi=answer.len();receipt_bytes=receipt_bytes.saturating_add(receipt_extent);
    surface_receipts.push(json!({"surfaceIdentity":key,"exactDeliveredAnswerByteSpan":[lo,hi],"actualSurfaceSha256":sha(&text),"actualCandidateOriginalFacetIds":facets,"actualNativeResponseProjectionNotWorldTruth":true}));
 };
 let source_labels=roots.iter().enumerate().map(|(i,r)|(r.as_str(),i+1)).collect::<BTreeMap<_,_>>();
 let projection=&body["sourceConditionalArgumentNetwork"]["actualOriginalQuestionProjection"];
 let mut exact_projection_ids=BTreeSet::new();
 for (i,row) in projection["actualScopedOriginalQueryResults"].as_array().into_iter().flatten().enumerate(){
    stop(c)?;let claims=row["actualGroundedPropositions"].as_array().into_iter().flatten().filter_map(|a|decode::<Atom>(a,"actual original research grounded proposition").ok()).map(|a|format!("{}{}({})",if a.negative{"not "}else{""},a.predicate,a.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>();
    let key=format!("exact-query:{i}");exact_projection_ids.insert(key.clone());
    let source=row["exactSourceScopes"].as_array().into_iter().flatten().filter_map(Value::as_str).filter_map(|v|serde_json::from_str::<Value>(v).ok()).filter_map(|v|v[0].as_str().and_then(|id|source_labels.get(id)).copied()).map(|n|n.to_string()).collect::<Vec<_>>().join(", ");
    append(key,format!("Original question, according to source {source}: {}.{}",claims.join("; "),if row["actualContrarySourceProofs"].as_array().is_some_and(|v|!v.is_empty()){" Contrary source evidence also remains."}else{""}),vec![]);
 }
 for(i,row)in projection["actualExplicitGroundOpposition"].as_array().into_iter().flatten().enumerate(){
    stop(c)?;let atom=&row["actualOppositeAtom"];let key=format!("exact-query-opposition:{i}");exact_projection_ids.insert(key.clone());append(key,format!("The selected source contains evidence opposing the requested proposition: {}{} {}.",if atom["negative"]==true{"not "}else{""},atom["predicate"].as_str().unwrap_or("relation"),atom["arguments"]),vec![]);
 }
 if projection["actualCrossScopeIdentityUnresolved"].as_array().is_some_and(|v|!v.is_empty()){append("exact-query-cross-scope".into(),"Additional possible bindings require an unestablished identity across original source scopes; I cannot equate their entities solely from matching names.".into(),vec![]);}
 let passages=body["exactOriginalPassages"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let fields=body["actualTypedFieldWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let memberships=|r:&Value|r["candidateObjectiveFacets"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
 let mut top_passage=BTreeMap::<String,usize>::new();let mut top_field=BTreeMap::<String,usize>::new();
 for(i,r)in passages.iter().enumerate(){stop(c)?;for id in memberships(r){top_passage.entry(id).or_insert(i);}}
 for(i,r)in fields.iter().enumerate(){stop(c)?;for id in memberships(r){top_field.entry(id).or_insert(i);}}
 let passage_text=|r:&Value|{let number=r["source"]["sourceId"].as_str().and_then(|id|source_labels.get(id)).copied().unwrap_or(0);let t=r["originalSpan"].as_str().unwrap_or("");let marker=if r["unresolvedOriginalPassage"]==true{"literal passage; interpretation unresolved"}else{"attributed source reading"};format!("Source {number}: {t} ({marker})")};
 let field_text=|r:&Value|{let number=r["source"]["sourceId"].as_str().and_then(|id|source_labels.get(id)).copied().unwrap_or(0);format!("Source {number}, observed {} = {}.",r["fieldPath"].as_str().unwrap_or("field"),r["actualObservedValue"])};
 // Each separate original request facet receives an evidential outcome
 // before surplus excerpts from a frequently matched facet are displayed.
 for f in body["candidateObjectiveFacetCoverage"].as_array().into_iter().flatten(){
    stop(c)?;let Some(id)=f["facetId"].as_str()else{continue;};let label=f["originalFacet"].as_str().unwrap_or("Original objective scope");
    append(format!("facet:{id}"),format!("
{label}"),vec![]);
    if let Some(&i)=top_passage.get(id){append(format!("passage:{i}"),passage_text(&passages[i]),memberships(&passages[i]));}
    if let Some(&i)=top_field.get(id){append(format!("field:{i}"),field_text(&fields[i]),memberships(&fields[i]));}
    if !top_passage.contains_key(id)&&!top_field.contains_key(id){append(format!("facet-gap:{id}"),"No exact relevant original evidence was established for this part.".into(),vec![]);}
 }
 // Preserve exact contrary source readings even if no conditional
 // rule closure was able to resolve the disagreement.
 for(i,item)in body["sourceRelationSynthesis"].as_array().into_iter().flatten().enumerate(){
    stop(c)?;if item["relation"]!="opposed-original-readings"{continue;}
    let signature=&item["exactReadingSignature"];
    append(format!("opposition:{i}"),format!("Opposing attributed source readings for {} {}. The disagreement remains unresolved.",signature["predicate"].as_str().unwrap_or("relation"),signature["arguments"]),vec![]);
    for(j,claim)in item["actualAttributedReadings"].as_array().into_iter().flatten().enumerate(){
        stop(c)?;if let Some(text)=claim["originalSpan"].as_str(){append(format!("opposition-source:{i}:{j}"),format!("Original contrary reading: {text}"),vec![]);}
    }
 }
 // Preserve every independently projected argument and contradiction before
 // additional raw evidence. Their stated qualification is unchanged.
 for(i,p)in body["sourceConditionalArgumentNetwork"]["paragraphs"].as_array().into_iter().flatten().filter_map(Value::as_str).enumerate(){
    stop(c)?;append(format!("argument:{i}"),p.to_owned(),vec![]);
 }
 for(i,gap)in body["nextResearchObjectives"].as_array().into_iter().flatten().enumerate(){
    stop(c)?;if let Some(text)=gap["nextOriginalResearchObjective"].as_str(){append(format!("gap:{i}"),format!("Open evidence: {text}"),vec![]);}
 }
 for(i,r)in passages.iter().enumerate(){stop(c)?;append(format!("passage:{i}"),passage_text(r),memberships(r));}
 for(i,r)in fields.iter().enumerate(){stop(c)?;append(format!("field:{i}"),field_text(r),memberships(r));}
 drop(append);
 let exact_projection_delivered=!exact_projection_ids.is_empty()&&exact_projection_ids.is_subset(&presented);
 let unresolved=body["candidateObjectiveFacetCoverage"].as_array().into_iter().flatten().filter_map(|f|f["facetId"].as_str()).filter(|id|!covered.contains(*id)).map(str::to_owned).collect::<Vec<_>>();
 if !omitted.is_empty(){answer.push_str(&format!("
{} additional original evidence or argument surfaces are retained in the source result but not included in this presentation allocation.",omitted.len()));}
 answer.push_str("
These are attributed originals and candidate comparisons, not independently established truth.");
 let used=required.saturating_add((answer.len()as u64).div_ceil(64));
 if used>work||answer.len()as u64>budget{return Err("E_RESOURCE: native research answer surface grant".into());}
 let receipt=json!({"actualOriginalFacetSurfaceCoverage":covered,"actualUnpresentedOriginalFacetIds":unresolved,"actualPresentedSourceSurfaceCount":presented.len(),"actualPresentationDeferredSurfaceIdentities":omitted,"actualFullSourceInventoryRetained":true,"actualOriginalResearchPresentationSha256":sha(&answer),"actualExactOriginalQuestionProjectionDelivered":exact_projection_delivered,"actualExactDeliveredSourceSurfaces":surface_receipts,"actualSourceSurfaceReceiptBytes":receipt_bytes,"actualPresentationBytes":answer.len(),"actualPresentationNotIndependentObjectiveFulfillment":true,"externalEffectsAuthorized":false});
 Ok((answer,receipt,used))
}
/// Source-driven report synthesis. It never lets a generated summary serve
/// as an independent source and will only make literal opposition/repetition
/// statements about exact shared semantic readings.
pub(super) fn answer(s:&mut Interaction,grant:&Value,c:&AtomicBool)->R<bool>{
 if !s.meaning.is_null()||!s.objective_analysis_authorized{return Ok(false);}
 let (original,_)=autonomous_goal_dialogue::actual_original_observations(s)?;let docs=s.evidence.explanatory_documents()?;
 if original.as_array().is_none_or(Vec::is_empty)&&docs.as_array().is_none_or(Vec::is_empty){return Ok(false);}
 let language=source_requested_operation::language_for_structure(s,grant)?;
 let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20);
 let model=if language=="en"{control_language_structure::embedded::model(memory/2).ok()}else{control_language_structure::multilingual_pack::get(&language,memory/2).ok().flatten().map(|p|&p.model)};
 let inquiry=if let Some(model)=model{
    let anchors=["synthesize","summarize","compare","contrast","investigate","research","explain","survey","review","derive"].into_iter().map(|lemma|json!({"lemma":lemma,"partOfSpeech":"v","sourceRole":"predicate"})).collect::<Vec<_>>();
    let ontology=json!([{"operationId":"original-multisource-research","requiresOriginalArgumentRole":false,"anchorConcepts":anchors}]);
    match source_requested_operation::select(s,model,&ontology,grant,c){Ok(v)=>v["actualQualifiedRequestedOperationScopes"].as_array().is_some_and(|rows|rows.iter().any(|r|r["actualRequestedNativeOperation"]=="original-multisource-research")),Err(e)if e.starts_with("E_RESOURCE")=>false,Err(e)=>return Err(e)}
 }else{false};
 // Preserve older exact English source-report requests if the native
 // structural resources cannot yet resolve a lexical request role.
 let preserved_legacy=language=="en"&&["synthesize","summarize","compare","contrast","research","findings","evidence","overview","contradiction","disagreement","agree on"].iter().any(|w|s.text.to_ascii_lowercase().contains(w));
 if !inquiry&&!preserved_legacy{return Ok(false);}
 s.phase="source-grounded-research-synthesis".into();s.pending=None;s.blocker=Value::Null;
 advance(s,grant,c)?;Ok(true)
}
/// The ordinary conversation and separately reviewed Work now traverse
/// the same renewable original-source inventory and native document
/// acquisition. This does not start a provider read or grant new authority.
fn unresolved_focused_publication(s:&mut Interaction)->bool{
 let request=&s.objective_analysis["actualFocusedSelectedPublicationResearch"];
 if request["actualOriginalOwnerSource"]!=s.source||request["actualOriginalObjectiveSha256"]!=sha(&s.text)||request["actualOriginalPublicationFocusIntentQualified"]!=true||request["actualResearchAttempted"]!=true||request["externalEffectsAuthorized"]!=false{return false;}
 s.answers["nativePublicationWork"]=json!({"state":"selected-source-focused-fallback","originalObjectiveSha256":sha(&s.text),"originalReportDigest":s.answers["reportDigest"],"actualOriginalArtifactRequestRetained":true,"actualIndependentResearchContentUnavailable":true,"externalEffectsAuthorized":false});s.phase="semantic-publication".into();s.blocker=Value::Null;true
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->R<()>{
 let objective=s.text.clone();let (original,scopes)=autonomous_goal_dialogue::actual_original_observations(s)?;let docs=s.evidence.explanatory_documents()?;
 if original.as_array().is_none_or(Vec::is_empty)&&docs.as_array().is_none_or(Vec::is_empty){s.pending=None;s.phase="done".into();s.blocker=Value::Null;s.answers=json!({"status":"source-research-unresolved","actualCurrentOriginalSourceScopeUnavailable":true});unresolved_focused_publication(s);return Ok(());}
 let contract=source_requested_operation::cached_current_contract(s).cloned().unwrap_or_else(||s.objective_analysis["sourceObligationContract"].clone());
 let mut q=json!({"objective":objective,"objectiveSource":s.source,"objectiveLanguage":s.language,"sourceObservations":original,"sourceScopes":scopes,"originalExplanatoryDocuments":docs,"originalRequestContract":contract,
    "catalog":s.integration_catalog,"projectCompetenceCatalog":s.project_competence_catalog,"resumableDocumentConceptAcquisition":true,"externalEffectsAuthorized":false,"grant":grant});
 if let Some(cp)=&s.pending{q["checkpoint"]=cp.clone();}
 let result=work(&q,c)?;let used=result["workThisGrant"].as_u64().unwrap_or(0);s.total_work=s.total_work.saturating_add(used);
 if result["complete"]==false{
    s.pending=result.get("checkpoint").filter(|c|c.is_object()).cloned();if s.pending.is_none(){return Err("E_INTEGRITY: original native research continuation missing".into());}
    s.blocker=result["blocker"].clone();s.answers=json!({"status":"source-research-evidence-acquisition-running","actualOriginalObjectiveSource":s.source,"externalEffectsAuthorized":false});return Ok(());
 }
 s.pending=None;
 if result["state"]!="source-synthesis-original-evidence-reviewed"{s.answers=json!({"status":"source-research-unresolved","actualNativeSourceSynthesisReceipt":result,"externalEffectsAuthorized":false});s.phase="done".into();s.blocker=Value::Null;unresolved_focused_publication(s);return Ok(());}
 let mut body=result["body"].clone();let mut roots=decode::<BTreeSet<String>>(&result["actualOriginalSourceRoots"],"actual original source research roots")?;
 let mut remainder=grant.clone();remainder["work"]=json!(grant["work"].as_u64().unwrap_or(0).saturating_sub(used));
 let relation=if remainder["work"].as_u64().unwrap_or(0)>0{match project_relational_knowledge_dialogue::evaluate(s,&objective,&original,&scopes,&remainder,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>Value::Null,Err(e)=>return Err(e)}}else{Value::Null};
 if relation.as_array().is_some_and(|a|!a.is_empty()){roots.extend(scopes.as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned));}
 body["currentFreshRetainedRelationMethodAssessment"]=relation.clone();
 let mut answer=result["response"].as_str().ok_or("E_INTEGRITY: exact native source presentation")?.to_owned();
 if body["actualNativeResearchPresentation"]["actualOriginalResearchPresentationSha256"]!=sha(&answer){return Err("E_INTEGRITY: original native research response surface changed".into());}
 answer.push_str(&project_relational_knowledge_dialogue::summary(&relation));
 if remainder["work"].as_u64().unwrap_or(0)>0&&!(body["sourceConditionalArgumentNetwork"]["actualOriginalQuestionProjection"]["actualExactSourceRelativeResult"]==true&&body["actualNativeResearchPresentation"]["actualExactOriginalQuestionProjectionDelivered"]==true){match super::source_rule_dialogue::for_original_source_question(s,None,&remainder,c){Ok(Some((receipt,text)))=>{body["actualNativeIndependentlyQualifiedSourceRuleAnswer"]=receipt;answer.push_str("\n");answer.push_str(&text);},Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e)}}
 let network=&body["sourceConditionalArgumentNetwork"];
 let question=&network["actualOriginalQuestionProjection"];
 let mut ledger=Value::Null;
 if question["actualOriginalObjectiveSource"]==s.source&&question["actualOriginalObjectiveSha256"]==sha(&s.text)&&network["independentNativeCertificateReplay"]["verified"]==true&&body["actualNativeResearchPresentation"]["actualExactOriginalQuestionProjectionDelivered"]==true{
    // Revalidate the retained source certificates against the live exact
    // reviewed source scope. The ledger contributes attributed meaning to
    // the common objective process, not proof of world truth or completion.
    let refs=s.evidence.explanatory_document_refs()?;let mut proof_routes=Vec::new();
    let scoped=question["actualScopedOriginalQueryResults"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let opposition=question["actualExplicitGroundOpposition"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    for row in scoped{proof_routes.extend(row["actualOriginalProofRoutes"].as_array().into_iter().flatten());for contrary in row["actualContrarySourceProofs"].as_array().into_iter().flatten(){proof_routes.push(&contrary["actualOriginalProofRoute"]);}}
    for row in opposition{proof_routes.push(&row["actualOriginalProofRoute"]);}
    let mut pins=BTreeSet::new();let mut exact=!proof_routes.is_empty();
    for route in proof_routes{for id in route["actualOriginalPassageWitnessIds"].as_array().into_iter().flatten().filter_map(Value::as_str){
       let witness=&network["actualOriginalPassageWitnessInventory"][id];let source=&witness["source"];
       let span=witness["sourceSpan"].as_array().filter(|v|v.len()==2).and_then(|v|Some((usize::try_from(v[0].as_u64()?).ok()?,usize::try_from(v[1].as_u64()?).ok()?)));
       let admitted=span.is_some_and(|(lo,hi)|refs.iter().any(|(root,hash,scope,text)|source["sourceId"]==*root&&source["sourceSha256"]==*hash&&source["sourceScopeDigest"]==scope.as_str()&&text.get(lo..hi).is_some_and(|raw|witness["originalSpan"]==raw&&witness["originalSpanSha256"]==sha(raw))));
       if admitted{pins.insert(digest("control.original-research-proof-source-witness",witness)?);}else{exact=false;}
    }}
    if exact&&!pins.is_empty(){let conflicts=!scoped.is_empty()&&(!opposition.is_empty()||scoped.iter().any(|r|r["actualContrarySourceProofs"].as_array().is_some_and(|v|!v.is_empty())));
       let state=if conflicts{"conflicting"}else if question["actualExactSourceRelativeResult"]==true||!opposition.is_empty()&&scoped.is_empty(){"conditional"}else{"unresolved"};
       ledger=json!({"schema":"asterion.control.native-original-source-obligation-outcomes/1","actualOriginalObjectiveSource":s.source,"actualOriginalObjectiveSha256":sha(&s.text),"actualOriginalSourceObligationOutcomes":[{"obligationId":digest("control.exact-original-research-question",&json!([s.source,s.text]))?,"originalSpan":[0,s.text.len()],"originalClauseSha256":sha(&s.text),"nativeMeaningDigest":digest("control.original-research-question-meaning",&question["actualOriginalNativeQuestionReading"])?,"state":state,"originalEvidenceDigests":pins,"compatibleBindingTuples":scoped}],"actualAllOriginalSourceObligationsFulfilled":false,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false});
    }
 }
 s.meaning=json!({"act":"source-grounded-research-synthesis","composition":"original-objective-multisource-synthesis/1","utteranceSource":s.source,"operandSources":roots,"actualOriginalNativeQuestionReading":question["actualOriginalNativeQuestionReading"]});
 let mut method_dependencies=body["actualProjectMethodReadingPriorTransfer"].as_array().into_iter().flatten()
    .flat_map(|r|r["retainedMethodPin"]["sourceDependencies"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 method_dependencies.extend(project_relational_knowledge_dialogue::dependencies(&relation));
 s.answers=json!({"status":"source-grounded-research-synthesis","synthesis":{"body":body,"digest":sha(&body.to_string())},"actualOriginalSourceRoots":roots,
    "projectCompetenceBinding":{"sourceDependencies":method_dependencies,"historicalValuesReused":false},"actualOriginalSourceObligationOutcomeLedger":ledger,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":answer,"basis":"same-native-renewable-original-source-synthesis"}));s.phase="done".into();s.blocker=Value::Null;Ok(())
}

#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct ResearchContinuation{schema:String,source_basis:String,contract:Value,structured:structured_inventory::Cursor,document_checkpoint:Option<Value>,acquired_documents:Option<Value>,
 #[serde(default)] body:Option<Value>,#[serde(default)] roots:Option<BTreeSet<String>>,#[serde(default)] argument:Option<argument_network::Cursor>,#[serde(default)] original_query_reading:Option<Value>}
fn research_basis(q:&Value,original:&[Value],docs:&[Value])->R<String>{
 let identity=|r:&Value|json!([r["sourceId"],r["sourceKind"],r["sourceRevision"],r["sourceSha256"],r["sourceScopeDigest"],r["selectedPointers"],r["originalIndependentWitnessSha256s"]]);
 digest("control.original-source-synthesis-basis",&json!([q["objective"],q["objectiveSource"],q["objectiveLanguage"],original.iter().map(identity).collect::<Vec<_>>(),docs.iter().map(identity).collect::<Vec<_>>()]))
}
fn suspend_research(state:ResearchContinuation,work:u64,blocker:Value)->R<Value>{
 let body=encode(&state)?;Ok(json!({"state":"suspended","complete":false,"checkpoint":{"body":body,"digest":digest("control.original-source-synthesis-continuation",&body)?},"workThisGrant":work,
    "blocker":blocker,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false}))
}
pub(super) fn work(q:&Value,c:&AtomicBool)->R<Value>{
 if q["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: original source synthesis is pure".into());}
 let objective=q["objective"].as_str().filter(|t|!t.trim().is_empty()).ok_or("E_INPUT: exact original source synthesis objective")?;
 let original=q["sourceObservations"].as_array().ok_or("E_TYPE: selected original source observations")?;
 let docs=q["originalExplanatoryDocuments"].as_array().ok_or("E_TYPE: selected original textual documents")?;
 let scopes=q["sourceScopes"].as_array().ok_or("E_TYPE: actual original source scopes")?;
 if original.len()+docs.len()==0{return Err("E_SCOPE: original source synthesis selection is empty".into());}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let scope_index=scopes.iter().filter_map(|row|row["sourceId"].as_str().zip(row["scopeDigest"].as_str()).map(|key|(key,row))).collect::<BTreeMap<_,_>>();
 if scope_index.len()!=scopes.len(){return Err("E_SCOPE: duplicate original source scope".into());}
 let mut seen=BTreeSet::new();
 // One original can have distinct exact structured and prose views. That
 // is additional representation of the same original, never a new
 // independent origin. Each reviewed projection is still independently
 // pinned to its actual source/scope bytes.
 for (kind,r) in original.iter().map(|r|(0u8,r)).chain(docs.iter().map(|r|(1u8,r))){
  let id=r["sourceId"].as_str().ok_or("E_SCOPE: original research source identity")?;let scope=r["sourceScopeDigest"].as_str().ok_or("E_SCOPE: original research exact scope")?;let sha=r["sourceSha256"].as_str().ok_or("E_SCOPE: original research exact source pin")?;
  if !seen.insert((kind,id,scope,sha))||r["externalEffectsAuthorized"]!=false||r["originalSourceSelected"]!=true||
    !scope_index.get(&(id,scope)).is_some_and(|x|x["ownerSelected"]==true&&x["externalEffectsAuthorized"]==false){
   return Err("E_SCOPE: exact selected source synthesis extent".into());
  }
 }
 let basis=research_basis(q,original,docs)?;let cp=&q["checkpoint"];
 let mut state=if cp["body"]["schema"]=="asterion.control.original-source-synthesis-continuation/2"{
    if cp["digest"]!=digest("control.original-source-synthesis-continuation",&cp["body"])?{return Err("E_INTEGRITY: original research continuation changed".into());}
    let state:ResearchContinuation=decode(&cp["body"],"original source synthesis continuation")?;if state.source_basis!=basis{return Err("E_REVISION: original selected research evidence changed".into());}state
 }else{
    let contract=objective_contract(objective,&q["originalRequestContract"],memory,c)?;
    ResearchContinuation{schema:"asterion.control.original-source-synthesis-continuation/2".into(),source_basis:basis,contract,structured:structured_inventory::Cursor::default(),document_checkpoint:(!cp.is_null()).then(||cp.clone()),acquired_documents:None,body:None,roots:None,argument:None,original_query_reading:None}
 };
 let initial=q["grant"]["work"].as_u64().unwrap_or(10000);let mut remaining=initial;
 if state.body.is_none(){
 let facets=facets(objective,&state.contract);let (hints,_)=reading_hints(objective,&q["projectCompetenceCatalog"],&q["sourceObservations"],&q["originalExplanatoryDocuments"],&[]);
 if let Some(blocker)=structured_inventory::advance(&mut state.structured,original,&facets,&hints,memory/2,&mut remaining,c)?{return suspend_research(state,initial-remaining,blocker);}
 if q["resumableDocumentConceptAcquisition"]==true&&!docs.is_empty()&&state.acquired_documents.is_none(){
    let retained=state.structured.retained_extent();let available=memory.saturating_sub(retained);
    if available==0||remaining==0{return suspend_research(state,initial-remaining,json!({"kind":if available==0{"memory"}else{"renewable-work-grant"},"minimumMemoryBytes":retained.saturating_add(1),"minimumWork":1}));}
    let result=crate::cognition::hybrid_workflow::hybrid_research::selected_document_concept_step_with_checkpoint(q,state.document_checkpoint.as_ref().unwrap_or(&Value::Null),available,remaining,c)?;
    remaining=remaining.saturating_sub(result["workThisGrant"].as_u64().unwrap_or(0));
    if result["complete"]!=true{state.document_checkpoint=Some(result["checkpoint"].clone());let mut blocker=result["blocker"].clone();if let Some(n)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(retained.saturating_add(n));}return suspend_research(state,initial-remaining,blocker);}
    state.document_checkpoint=None;state.acquired_documents=Some(result);
 }
 // Acquire the exact original native question once, before filtering
 // admitted document meaning. The same receipt drives final proof replay.
 if state.acquired_documents.is_some()&&state.original_query_reading.is_none(){
    let retained=state.structured.retained_extent().saturating_add(super::serialized_extent(state.acquired_documents.as_ref().unwrap())?.saturating_mul(2));
    let available=memory.saturating_sub(retained);
    let charge=(objective.chars().count()as u64).saturating_mul(64).max(64);
    let required=argument_network::original_query_memory(q,available)?;
    if remaining<charge||available<required{return suspend_research(state,initial-remaining,json!({"kind":if available<required{"memory"}else{"renewable-work-grant"},
        "minimumMemoryBytes":retained.saturating_add(required),"minimumWork":charge,"actualOriginalDocumentEvidenceRetainedBeforeQueryReading":true}));}
    remaining-=charge;
    let bootstrap=super::super::language::execute_cancelable(&json!({"operation":"cognition.language.bootstrap"}),c)?;
    let source=q["objectiveSource"].as_str().ok_or("E_SCOPE: original research objective identity")?;
    match document_open_reading_in_language(objective,source,&bootstrap["model"],None,true,q["objectiveLanguage"].as_str(),available,c){
       Ok(reading)=>state.original_query_reading=Some(reading.unwrap_or(Value::Null)),
       Err(e)if e.starts_with("E_RESOURCE")=>return suspend_research(state,initial-remaining,json!({"kind":"memory",
           "minimumMemoryBytes":memory.saturating_mul(2),"actualOriginalDocumentEvidenceRetainedBeforeQueryReading":true})),
       Err(e)=>return Err(e)
    }
 }
 let proof_count=state.structured.fields.len()as u64+state.acquired_documents.as_ref().and_then(|a|a["actualOriginalDocumentSemanticLeaves"].as_array()).map_or(0,|r|r.len()as u64);
 let synthesis_work=proof_count.saturating_mul(32).saturating_add((facets.len()as u64).saturating_mul(64)).max(32);
 if remaining<synthesis_work{return suspend_research(state,initial-remaining,json!({"kind":"renewable-work-grant","minimumWork":synthesis_work,"actualCompleteSourceInventoryRetained":true}));}
 remaining-=synthesis_work;
 let structured_report=state.structured.report(original.len(),Value::Null);
 let acquired=state.acquired_documents.take();
 let model=if acquired.is_some()||docs.is_empty(){Value::Null}else{super::super::language::execute_cancelable(&json!({"operation":"cognition.language.bootstrap"}),c)?};
 let Some((mut body,roots))=build(objective,&q["objectiveSource"],state.contract.clone(),&q["sourceObservations"],&q["sourceScopes"],&q["originalExplanatoryDocuments"],&model["model"],
  &q["catalog"],&q["projectCompetenceCatalog"],std::mem::take(&mut state.structured.fields),memory,remaining,Some(structured_report),acquired.as_ref(),state.original_query_reading.as_ref(),c)?else{return Ok(json!({"state":"source-synthesis-no-relevant-original-witness","actualGeneralizedDocumentExplanationStudy":acquired.as_ref().map(|a|a["actualGeneralizedDocumentExplanationStudy"].clone()).unwrap_or(Value::Null),"externalEffectsAuthorized":false,"sourceTruthIndependentlyEstablished":false,"complete":true}));};
 if let Some(a)=acquired{body["actualGeneralizedDocumentExplanationStudy"]=a["actualGeneralizedDocumentExplanationStudy"].clone();}
 state.body=Some(body);state.roots=Some(roots);
 }
 if state.body.as_ref().is_none_or(|b|b["actualNativeArgumentProjectionProcessingFinished"]!=true){
    let body=state.body.as_ref().ok_or("E_STATE: retained original research body")?;
    let readings=body["exactOriginalPassages"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let held=super::serialized_extent(body)?.saturating_mul(8);
    let Some(available)=memory.checked_sub(held).filter(|n|*n>0)else{return suspend_research(state,initial-remaining,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1),"actualCompleteOriginalSourceBodyRetained":true}));};
    if state.argument.is_none(){let mut cursor=argument_network::Cursor::new(readings)?;
        if let Some(reading)=state.original_query_reading.take(){cursor.retain_original_query_reading(reading);}state.argument=Some(cursor);}
    let (argument,blocker)=argument_network::advance(state.argument.as_mut().unwrap(),readings,q,available,&mut remaining,c)?;
    if let Some(mut blocker)=blocker{if let Some(n)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(held.saturating_add(n));}return suspend_research(state,initial-remaining,blocker);}
    let body=state.body.as_mut().ok_or("E_STATE: complete original research body")?;
    body["sourceConditionalArgumentNetwork"]=argument.unwrap_or(Value::Null);body["actualNativeArgumentProjectionProcessingFinished"]=json!(true);state.argument=None;
 }
 let body=state.body.as_ref().ok_or("E_STATE: original research presentation body")?;
 let roots=state.roots.as_ref().ok_or("E_STATE: original research root inventory")?;
 let held=super::serialized_extent(body)?.saturating_mul(8);
 let available=memory.saturating_sub(held);let need=render_minimum_work(body).saturating_add(16);
 if available<8192||remaining<need{return suspend_research(state,initial-remaining,json!({"kind":if available<8192{"memory"}else{"renewable-work-grant"},"minimumMemoryBytes":held.saturating_add(8192),"minimumWork":need,"actualCompletedSourceArgumentRetainedForPresentation":true}));}
 let(response,presentation,used)=match render(body,roots,available,remaining,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return suspend_research(state,initial-remaining,json!({"kind":"renewable-work-grant","minimumWork":need.saturating_mul(2),"actualCompletedSourceArgumentRetainedForPresentation":true})),Err(e)=>return Err(e)};
 remaining=remaining.saturating_sub(used);
 let mut body=state.body.take().ok_or("E_STATE: complete original source presentation")?;body["actualNativeResearchPresentation"]=presentation;
 let roots=state.roots.take().ok_or("E_STATE: original research root inventory")?;
 Ok(json!({"state":"source-synthesis-original-evidence-reviewed","body":body,"digest":sha(&body.to_string()),"response":response,"actualOriginalSourceRoots":roots,"workThisGrant":initial-remaining,
   "actualOriginalSourceWitnessesEstablished":true,"sourceTruthIndependentlyEstablished":false,"methodOutcomeIndependentlyQualified":false,"externalEffectsAuthorized":false,"complete":true}))
}
