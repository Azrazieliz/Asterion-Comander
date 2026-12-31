//! Original multi-sentence objective structure. Sentence-local inference
//! preserves every source byte and avoids forcing unrelated sentences into
//! a single dependency root. Cross-sentence references remain hypotheses.
use super::{analyze,hash,StructureModel,Result,cancelled,boundary::{self,BoundaryModel},semantic_graph::{self,SemanticGraphModel}};
use serde_json::{json,Value};use std::{collections::BTreeSet,sync::atomic::AtomicBool};
fn shift_id(value:&mut Value,offset:u64)->Result<()>{let n=value.as_u64().ok_or("E_DISCOURSE: source token ID")?;if n!=0{*value=json!(n.checked_add(offset).ok_or("E_RESOURCE: source token identity")?);}Ok(())}
fn shift_optional_id(value:&mut Value,offset:u64)->Result<()>{if !value.is_null(){shift_id(value,offset)?;}Ok(())}
fn shift_span(value:&mut Value,offset:u64)->Result<()>{
    let span=value.as_array_mut().filter(|v|v.len()==2).ok_or("E_DISCOURSE: original source span")?;
    for n in span{let number=n.as_u64().ok_or("E_DISCOURSE: source byte position")?;*n=json!(number.checked_add(offset).ok_or("E_RESOURCE: source byte extent")?);}Ok(())
}
fn shifted_spans(rows:&mut Value,offset:u64)->Result<()>{for span in rows.as_array_mut().ok_or("E_DISCOURSE: source spans")?{shift_span(span,offset)?;}Ok(())}
fn shift_frame(frame:&mut Value,token_offset:u64,byte_offset:u64)->Result<()>{
    shift_id(&mut frame["head"],token_offset)?;shift_id(&mut frame["parent"],token_offset)?;
    shift_span(&mut frame["predicateSpan"],byte_offset)?;shifted_spans(&mut frame["sourceSpans"],byte_offset)?;
    for arg in frame["arguments"].as_array_mut().ok_or("E_DISCOURSE: argument frames")?{shift_id(&mut arg["head"],token_offset)?;
        for token in arg["tokens"].as_array_mut().ok_or("E_DISCOURSE: argument tokens")?{shift_id(token,token_offset)?;}shifted_spans(&mut arg["sourceSpans"],byte_offset)?;}
    Ok(())
}
pub fn analyze_document(structure:&StructureModel,boundary:&BoundaryModel,text:&str,memory:u64,c:&AtomicBool)->Result<Value>{
    let segments=boundary::segments(boundary,text,c)?;
    if segments.len()==1&&segments[0]["kind"]=="sentence-hypothesis"{return analyze(structure,text,memory,c);}
    let mut tokens=vec![];let mut frames=vec![];let mut roots=vec![];let mut records=vec![];
    let mut covered=0usize;let mut retained=0u64;let mut references=vec![];
    for (index,segment)in segments.iter().enumerate(){cancelled(c)?;
        let source_span=segment["byteSpan"].as_array().ok_or("E_DISCOURSE: original segment span")?;
        let a=source_span[0].as_u64().ok_or("E_DISCOURSE: original start")?as usize;let b=source_span[1].as_u64().ok_or("E_DISCOURSE: original end")?as usize;
        let literal=text.get(a..b).ok_or("E_DISCOURSE: original segment boundary")?;if a!=covered||segment["originalText"]!=literal{return Err("E_DISCOURSE: original segmentation changed bytes".into());}covered=b;
        let token_offset=tokens.len()as u64;
        if segment["kind"]!="sentence-hypothesis"||!literal.chars().any(|ch|ch.is_alphanumeric()){
            records.push(json!({"segment":index+1,"byteSpan":[a,b],"kind":segment["kind"],"tokenOffset":token_offset,"tokenCount":0,"root":Value::Null}));continue;
        }
        let mut graph=analyze(structure,literal,memory.saturating_sub(retained),c)?;
        let local_root=graph["root"].as_u64().ok_or("E_DISCOURSE: local root")?;let root=local_root.checked_add(token_offset).ok_or("E_RESOURCE: discourse root")?;roots.push(root);
        let rows=graph["tokens"].as_array_mut().ok_or("E_DISCOURSE: local tokens")?;
        let count=rows.len();for token in rows{cancelled(c)?;shift_id(&mut token["id"],token_offset)?;shift_id(&mut token["head"],token_offset)?;shift_span(&mut token["byteSpan"],a as u64)?;token["sentence"]=json!(index+1);}
        let mut local=graph["tokens"].take().as_array_mut().ok_or("E_DISCOURSE: local tokens moved")?.drain(..).collect::<Vec<_>>();
        let mut local_frames=graph["frames"].take().as_array_mut().ok_or("E_DISCOURSE: local frames moved")?.drain(..).collect::<Vec<_>>();
        for frame in &mut local_frames{shift_frame(frame,token_offset,a as u64)?;frame["sentence"]=json!(index+1);frame["questionPunctuation"]=graph["questionPunctuation"].clone();}
        // Antecedents are source mentions, not an asserted binding. Keep
        // earlier possible nominal heads and original spans for confirmation.
        for token in &local{cancelled(c)?;
            if token["partOfSpeech"]!="PRON"||token["tag"].as_str().is_some_and(|tag|tag.contains("PronType=Int")||tag.contains("PronType=Rel")){continue;}
            let antecedents=tokens.iter().rev().filter(|n:& &Value|matches!(n["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"))&&
                !matches!(n["relation"].as_str(),Some("compound"|"flat"|"fixed")))
                .map(|n|json!({"token":n["id"],"surface":n["surface"],"sourceSpan":n["byteSpan"],"sentence":n["sentence"]})).collect::<Vec<_>>();
            if !antecedents.is_empty(){let candidate=json!({"referenceToken":token["id"],"referenceSpan":token["byteSpan"],"antecedentCandidates":antecedents,"referenceEstablished":false});
                retained=retained.saturating_add((serde_json::to_vec(&candidate).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4));references.push(candidate);}
        }
        retained=retained.saturating_add((serde_json::to_vec(&local).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4)).saturating_add((serde_json::to_vec(&local_frames).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4));
        if retained>memory{return Err(format!("E_RESOURCE: retained discourse hypotheses require {retained} bytes"));}
        records.push(json!({"segment":index+1,"byteSpan":[a,b],"kind":"sentence-hypothesis","tokenOffset":token_offset,"tokenCount":count,"root":root,"questionPunctuation":graph["questionPunctuation"]}));
        tokens.append(&mut local);frames.append(&mut local_frames);
    }
    if covered!=text.len(){return Err("E_DISCOURSE: original text not preserved".into());}
    let root=*roots.first().ok_or("E_DISCOURSE: no natural-language objective sentence")?;
    Ok(json!({"schema":"asterion.control.general-structure-analysis/1","modelRevision":structure.revision,"language":structure.language,"originalSha256":hash(text.as_bytes()),"originalByteCount":text.len(),
        "root":root,"sentenceRoots":roots,"sentenceSegments":records,"tokens":tokens,"frames":frames,"questionPunctuation":text.trim_end().ends_with('?'),"boundaryModelRevision":boundary.revision,
        "contextualReferenceHypotheses":references,"structuralHypothesisComplete":true,"semanticMeaningEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false,"independentBroadLanguageQualified":false}))
}
fn local_id(value:&mut Value,offset:u64)->Result<()>{let id=value.as_u64().ok_or("E_DISCOURSE: local token ID")?;if id!=0{*value=json!(id.checked_sub(offset).ok_or("E_DISCOURSE: sentence token ownership")?);}Ok(())}
fn local_span(value:&mut Value,offset:u64)->Result<()>{let s=value.as_array_mut().filter(|v|v.len()==2).ok_or("E_DISCOURSE: local source span")?;for n in s{*n=json!(n.as_u64().and_then(|v|v.checked_sub(offset)).ok_or("E_DISCOURSE: local source boundary")?);}Ok(())}
/// The semantic classifier was fitted on sentence-local dependency graphs;
/// do not let roots from other sentences become artificial siblings.
pub fn annotate_document(semantic:&SemanticGraphModel,structure:&StructureModel,text:&str,graph:&Value,memory:u64,c:&AtomicBool)->Result<Value>{
    let Some(segments)=graph["sentenceSegments"].as_array()else{return semantic_graph::annotate_graph(semantic,structure,text,graph,memory,c);};
    let all=graph["tokens"].as_array().ok_or("E_DISCOURSE: global source tokens")?;
    let(mut nodes,mut relations,mut roles)=(vec![],vec![],vec![]);let mut retained=0u64;
    for segment in segments.iter().filter(|row|row["tokenCount"].as_u64().unwrap_or(0)>0){cancelled(c)?;
        let a=segment["byteSpan"][0].as_u64().ok_or("E_DISCOURSE: segment start")?;let b=segment["byteSpan"][1].as_u64().ok_or("E_DISCOURSE: segment end")?;
        let offset=segment["tokenOffset"].as_u64().ok_or("E_DISCOURSE: token offset")?;let count=segment["tokenCount"].as_u64().ok_or("E_DISCOURSE: token count")?;
        let local_text=text.get(a as usize..b as usize).ok_or("E_DISCOURSE: segment source boundary")?;
        let mut local=all.get(offset as usize..(offset+count)as usize).ok_or("E_DISCOURSE: segment token range")?.to_vec();
        for row in &mut local{local_id(&mut row["id"],offset)?;local_id(&mut row["head"],offset)?;local_span(&mut row["byteSpan"],a)?;}
        let local_graph=json!({"modelRevision":structure.revision,"originalSha256":hash(local_text.as_bytes()),"tokens":local});
        let mut result=semantic_graph::annotate_graph(semantic,structure,local_text,&local_graph,memory.saturating_sub(retained),c)?;
        for mut node in result["semanticNodes"].take().as_array_mut().ok_or("E_DISCOURSE: semantic nodes")?.drain(..){shift_id(&mut node["id"],offset)?;shift_span(&mut node["byteSpan"],a)?;nodes.push(node);}
        for mut relation in result["relationalHypotheses"].take().as_array_mut().ok_or("E_DISCOURSE: semantic relations")?.drain(..){shift_id(&mut relation["marker"],offset)?;shift_optional_id(&mut relation["governorCandidate"],offset)?;shift_optional_id(&mut relation["objectCandidate"],offset)?;shift_span(&mut relation["originalSpan"],a)?;relations.push(relation);}
        for mut role in result["constructionRoleHypotheses"].take().as_array_mut().ok_or("E_DISCOURSE: semantic roles")?.drain(..){shift_id(&mut role["roleToken"],offset)?;for root in role["candidateConstructionAnchors"].as_array_mut().ok_or("E_DISCOURSE: construction anchors")?{shift_id(root,offset)?;}shift_span(&mut role["sourceSpan"],a)?;roles.push(role);}
        retained=([&nodes,&relations,&roles].iter().map(|rows|serde_json::to_vec(rows).map(|v|v.len()as u64)).collect::<std::result::Result<Vec<_>,_>>().map_err(|e|e.to_string())?.iter().sum::<u64>()).saturating_mul(4);
        if retained>memory{return Err(format!("E_RESOURCE: retained discourse semantics require {retained} bytes"));}
    }
    Ok(json!({"schema":"asterion.control.semantic-graph-hypothesis/1","originalSha256":hash(text.as_bytes()),"modelRevision":semantic.revision,"semanticNodes":nodes,"relationalHypotheses":relations,"constructionRoleHypotheses":roles,
        "contextualReferenceHypotheses":graph["contextualReferenceHypotheses"],"meaningEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))
}

/// A single source-preserving boundary and clause contract for all locally
/// available native structural languages. Boundary classification proposes
/// original byte spans; the language-specific dependency analysis remains
/// sentence-local, without forcing a whole multilingual utterance into
/// one root or asserting bilingual/semantic qualification.
/// Reopen an actual competing interpretation where the primary source
/// syntax has left possible predicate content unbound, several propositions
/// in one scope, a question with unresolved answer obligations, or ambiguous
/// polarity. This prioritizes the source evidence, never a particular
/// specialist or anticipated question. Unexpanded lower-priority source
/// segments retain their exact primary evidence and remain identifiable.
fn competing_structure_scopes(contract:&Value,graph:&Value,original:&str)->BTreeSet<[usize;2]>{
 let rows=contract["candidateObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let segments=graph["sentenceSegments"].as_array().cloned().unwrap_or_else(||vec![json!({"byteSpan":[0,original.len()],"questionPunctuation":graph["questionPunctuation"]})]);
 let span=|v:&Value,key:&str|->Option<[usize;2]>{let p:[usize;2]=serde_json::from_value(v[key].clone()).ok()?;original.get(p[0]..p[1])?;Some(p)};
 let mut selected=BTreeSet::new();
 for seg in segments{
  let Some(p)=span(&seg,"byteSpan")else{continue;};
  let inside=|a:[usize;2]|a[0]>=p[0]&&a[1]<=p[1];
  let clauses=rows.iter().filter(|r|span(r,"predicateSpan").is_some_and(inside)).collect::<Vec<_>>();
  let local=tokens.iter().filter(|r|span(r,"originalSpan").is_some_and(inside)).collect::<Vec<_>>();
  let unbound_verbal=local.iter().any(|t|t["partOfSpeech"]=="VERB"&&!matches!(t["dependentRole"].as_str(),Some("aux"|"aux:pass"|"cop"))&&
      !clauses.iter().any(|r|r["predicateSpan"]==t["originalSpan"]));
  let unbound_negative=local.iter().any(|t|t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("Polarity=Neg")))&&
      !clauses.iter().any(|r|r["negativeDirectiveSignal"]==true)&&unbound_verbal;
  if local.len()>1&&(unbound_verbal||unbound_negative||clauses.len()>1||seg["questionPunctuation"]==true){selected.insert(p);}
 }
 selected
}
pub fn original_request_contract(structure:&StructureModel,original:&str,memory:u64,c:&AtomicBool)->Result<Value>{
    let graph=if let Ok(boundary)=crate::embedded_boundary::model(memory/4){
        analyze_document(structure,boundary,original,memory/2,c)?
    }else{analyze(structure,original,memory/2,c)?};
    let mut contract=crate::objective::source_contract_from_graph(structure,original,&graph,&Value::Null)?;
    complete_original_request_contract_from_graph(structure,&graph,original,&mut contract,None,memory,c)?;
    Ok(contract)
}

/// The deeper ordinary analyst may already have acquired the exact original
/// dependency graph and semantic annotations. Complete that same graph
/// through the same structural alternative and pragmatic acquisition route,
/// rather than returning a less capable bare source contract or reparsing
/// unchanged source bytes. A prior source-bound result can supply only the
/// independent scope fields, preserving this analyst's original semantic rows.
pub fn complete_original_request_contract_from_graph(structure:&StructureModel,graph:&Value,original:&str,contract:&mut Value,retained:Option<&Value>,memory:u64,c:&AtomicBool)->Result<()>{
    if graph["originalSha256"]!=hash(original.as_bytes())||graph["modelRevision"]!=structure.revision||
       contract["originalObjective"]!=original||contract["originalSha256"]!=hash(original.as_bytes())||contract["sourceStructureRevision"]!=structure.revision{
        return Err("E_INTEGRITY: original common source contract graph identity".into());
    }
    cancelled(c)?;
    if let Some(prior)=retained.filter(|p|p["originalObjective"]==original&&p["originalSha256"]==contract["originalSha256"]&&p["sourceStructureRevision"]==structure.revision&&p["sourceTokens"]==contract["sourceTokens"]&&
      p["actualSourcePragmaticCompositionProfile"]=="native-source-pragmatic-composition/4"&&p["actualSourceAdaptiveAlternativeCoverageProfile"]=="native-source-adaptive-structural-alternatives/1"&&
      p["actualPragmaticDemandAcquisitionDeferred"].is_null()&&p["actualProjectedPragmaticScopeDeferred"]!=true&&
      p["structuralAlternativeCoverage"]["unexaminedSourceSpans"].as_array().is_some_and(|r|r.is_empty())){
        let exact_retained_extent=serde_json::to_vec(prior).map_err(|e|e.to_string())?.len()as u64;
        if exact_retained_extent.saturating_mul(8)<=memory{
        for key in ["actualOriginalScopedConceptualRoleProfiles","actualAlternativeConceptualProjectionDeferredToRelevantMechanism","alternativeStructuralReadings","unresolvedPotentialObligations","actualOriginalLexicallyGroundedCompetingCategoryEvidence","actualSourceAdaptiveAlternativeCoverageProfile","actualStructuralAlternativeAcquisitionGrantBytes","structuralAlternativeCoverage","actualSourceDiscourseSegmentationProfile","actualSourcePragmaticCompositionProfile","actualPragmaticDemandAcquisitionGrantBytes","actualNativeSentenceBoundaryModelRevision","actualOriginalRequestSentenceSegments","originalStructuralScopeGraph","actualAlternativeOriginalStructuralScopeGraphs"]{
            if let Some(value)=prior.get(key){contract[key]=value.clone();}
        }
        contract["actualExactEarlierSharedScopeAcquisitionReused"]=json!(true);return Ok(());}
    }
    let competing=competing_structure_scopes(contract,graph,original);
    crate::objective::structural_alternatives(structure,original,graph,contract,memory,Some(&competing),c)?;
    enrich_original_request_scope(structure,graph,original,contract,memory,c)
}

/// Enrich the exact same acquired original syntax with productive pragmatic
/// demand and connective meaning. Both the common fast request contract
/// and the deeper objective analyzer use this one route, without a second
/// source dependency parse or an inferred owner permission.
pub(crate) fn enrich_original_request_scope(structure:&StructureModel,graph:&Value,original:&str,contract:&mut Value,memory:u64,c:&AtomicBool)->Result<()>{
    if contract["originalObjective"]!=original||contract["originalSha256"]!=crate::hash(original.as_bytes()){return Err("E_INTEGRITY: original pragmatic request source changed".into());}
    contract["actualSourceDiscourseSegmentationProfile"]=json!("native-original-sentence-local-contract/3");
    // Dependency coordinates remain compatible with historical source
    // proofs; ordinary understanding must reopen any older cached meaning
    // that predates acquired pragmatic operators and participant control.
    contract["actualSourcePragmaticCompositionProfile"]=json!("native-source-pragmatic-composition/4");
    contract["actualPragmaticDemandAcquisitionGrantBytes"]=json!(memory/2);
    contract["actualNativeSentenceBoundaryModelRevision"]=graph["boundaryModelRevision"].clone();
    contract["actualOriginalRequestSentenceSegments"]=if graph["sentenceSegments"].is_array(){graph["sentenceSegments"].clone()}else{json!([{"segment":0,"kind":"sentence-hypothesis","byteSpan":[0,original.len()],"root":graph["root"],"questionPunctuation":graph["questionPunctuation"]}])};
    let scope=&contract["originalStructuralScopeGraph"];
    let relevant=scope["actualStructuralDemandSkeleton"].as_array().is_some_and(|v|!v.is_empty())||
        scope["scopeEdges"].as_array().is_some_and(|v|!v.is_empty())||
        contract["actualOriginalRequestSentenceSegments"].as_array().into_iter().flatten().any(|r|r["questionPunctuation"]==true)||
        scope["clauses"].as_array().into_iter().flatten().any(|r|r["localOperatorWitnesses"].as_array().is_some_and(|v|!v.is_empty())||
            r["argumentRoleWitnesses"].as_array().into_iter().flatten().any(|v|v["actualRoleHead"]["predictedDependencyRole"].as_str().is_some_and(|p|p.starts_with("obl"))));
    if relevant{
       match crate::conceptual_roles::interpret_structural_scope(structure,graph,original,0,memory/2,c){
        Ok(enriched) if enriched["schema"]=="asterion.control.original-scoped-role-graph/1"&&enriched["originalSourceSha256"]==contract["originalSha256"]&&
            enriched["sourceStructureRevision"]==structure.revision&&enriched["originalSourceOffset"]==0&&enriched["externalEffectsAuthorized"]==false=>{
            if enriched["actualScopedPragmaticDemandGraph"]["actualNativePragmaticScopeResourceDeferred"]==true||
               enriched["actualDeferredOriginalPragmaticLexicalDomains"].as_array().is_some_and(|v|!v.is_empty()){
                contract["actualPragmaticDemandAcquisitionDeferred"]=json!({"actualOriginalScopePreserved":true,
                  "actualPragmaticLexicalInventoryDeferred":enriched["actualDeferredOriginalPragmaticLexicalDomains"],
                  "actualRetainedScopeResourceBoundary":enriched["actualScopedPragmaticDemandGraph"]["actualEstimatedRetainedPragmaticBytes"],
                  "actualAttemptedScopeMemoryGrantBytes":memory/2,"meaningEstablished":false});
            }
            contract["originalStructuralScopeGraph"]=enriched;
        },
        Ok(_)=>return Err("E_INTEGRITY: enriched original pragmatic scope identity".into()),
        Err(error)if error.starts_with("E_CANCELLED")||error.starts_with("E_INTEGRITY")=>return Err(error),
        Err(error)=>{contract["actualPragmaticDemandAcquisitionDeferred"]=json!({"actualOriginalScopePreserved":true,"diagnostic":error,"meaningEstablished":false});},
       }
    }
    // Independently acquired scope alternatives remain attached to the
    // same original contract. A recovered dependency never overwrites the
    // canonical primary syntax or discharges another request obligation.
    let mut projected=Vec::new();
    if let Some(g)=recover_marked_subordinate_projection(structure,original,graph)?{projected.push(g);}
    let mut alternatives=Vec::new();let mut retained=(serde_json::to_vec(contract).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8);
    for candidate in projected{cancelled(c)?;
      let local=memory.saturating_sub(retained)/2;if local==0{contract["actualProjectedPragmaticScopeDeferred"]=json!(true);break;}
      match crate::conceptual_roles::interpret_structural_scope(structure,&candidate,original,0,local,c){
       Ok(scope) if scope["originalSourceSha256"]==contract["originalSha256"]&&scope["sourceStructureRevision"]==structure.revision&&scope["originalSourceOffset"]==0&&scope["externalEffectsAuthorized"]==false=>{
        let proof=json!({"actualProjectedOriginalScopeGraph":scope,"actualOriginalStructureProjectionEvidence":candidate.get("actualMarkedSubordinateScopeProjectionEvidence").or_else(||candidate.get("actualOriginalFocusedRelativePredicateProjection")),"actualPrimaryScopeUnchanged":true});
        let bytes=(serde_json::to_vec(&proof).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8);if retained.saturating_add(bytes)>memory/2{contract["actualProjectedPragmaticScopeDeferred"]=json!(true);break;}retained+=bytes;alternatives.push(proof);
       },Ok(_)=>return Err("E_INTEGRITY: projected original semantic scope identity".into()),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(_)=>contract["actualProjectedPragmaticScopeDeferred"]=json!(true)
      }
    }
    if !alternatives.is_empty(){contract["actualAlternativeOriginalStructuralScopeGraphs"]=json!(alternatives);}
    crate::conceptual_roles::bind_pragmatic_demands_to_request_force(contract)?;
    Ok(())
}

/// Separate requested clause content from other original sentences and
/// enclosing source context. Negative directives and first-person
/// metadiscourse are not independent retrieval requests just because
/// their words appear before a new request. Every omitted interpretation
/// remains in the original full contract; this is a retrieval proposal.
/// Reopen original structural speech-force evidence. A second-person
/// participant is not an instruction; an interrogative embedded in a
/// reported proposition is not a new independent request. This is shared
/// by retrieval and ordinary operation admission.
/// A structured source operand is not a second linguistic clause. Admit
/// the exact independently parsed linguistic prefix only when the complete
/// owner source and literal spans still match their original byte identities.
/// The result does not confer any action or effect authority.
pub fn original_linguistic_scope_digest(contract:&Value)->Option<&str>{
    let whole=contract["originalSha256"].as_str()?;
    let receipt=&contract["actualOriginalStructuredLiteralSource"];
    if receipt.is_null(){return Some(whole);}
    let text=contract["originalObjective"].as_str()?;
    if contract["actualFullLinguisticScopeNotClaimedByPrefix"]!=true||receipt["schema"]!="asterion.control.original-structured-literal-source/1"||receipt["externalEffectsAuthorized"]!=false||receipt["actualOriginalObjectiveSha256"]!=whole||hash(text.as_bytes())!=whole{return None;}
    let first=receipt["actualOriginalNaturalLanguageSpan"].as_array()?;let second=receipt["actualOriginalLiteralSpan"].as_array()?;
    if first.len()!=2||second.len()!=2||first[0].as_u64()!=Some(0)||first[1]!=second[0]{return None;}
    let a=usize::try_from(first[1].as_u64()?).ok()?;let z=usize::try_from(second[1].as_u64()?).ok()?;
    let prefix=text.get(..a)?;let literal=text.get(a..z)?;if !text.get(z..)?.trim().is_empty(){return None;}
    let pin=receipt["actualOriginalNaturalLanguageSha256"].as_str()?;
    if hash(prefix.as_bytes())!=pin||contract["actualOriginalLinguisticPrefixSha256"]!=pin||receipt["actualOriginalLiteralSha256"]!=hash(literal.as_bytes())||receipt["actualLiteralIsNotAnIndependentNaturalLanguageDirective"]!=true{return None;}
    let value=serde_json::from_str::<Value>(literal).ok()?;if !(value.is_array()&&receipt["actualLiteralValueKind"]=="array"||value.is_object()&&receipt["actualLiteralValueKind"]=="object"){return None;}
    Some(pin)
}
pub fn original_clause_request_force(contract:&Value,row:&Value)->Value{
    let rows=contract["candidateObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let id=&row["clauseId"];let graph=&contract["originalStructuralScopeGraph"];
    let owned=graph["clauses"].as_array().into_iter().flatten().find(|r|r["clauseTokenId"]==*id).and_then(|r|r["ownedSourceTokenIds"].as_array());
    let local=|token:&Value|owned.map_or_else(||token["tokenId"]==*id||token["predictedParent"]==*id,|ids|ids.contains(&token["tokenId"]));
    let local_wh=tokens.iter().filter(|t|local(t)&&t["observedStructuralTag"].as_str().is_some_and(|tag|tag.contains("PronType=Int")||tag.contains("Mood=Int"))).map(|t|t["tokenId"].clone()).collect::<Vec<_>>();
    let role_span=|r:&Value,t:&Value|{
        let bounds=|v:&Value|v[0].as_u64().zip(v[1].as_u64());
        bounds(&r["originalSpan"]).zip(bounds(&t["originalSpan"])).is_some_and(|((a,b),(x,y))|a<=x&&x<y&&y<=b)
    };
    let subject_roles=row["originalArgumentRoles"].as_array().into_iter().flatten().filter(|a|a["role"].as_str().is_some_and(|x|x.starts_with("nsubj")||x=="subject")).collect::<Vec<_>>();
    let addressed=subject_roles.iter().any(|a|tokens.iter().any(|t|role_span(a,t)&&t["observedStructuralTag"].as_str().is_some_and(|tag|tag.contains("Person=2"))));
    let subject_start=subject_roles.iter().filter_map(|a|a["originalSpan"][0].as_u64()).min();
    let inverted=tokens.iter().filter(|t|t["predictedParent"]==*id&&t["partOfSpeech"]=="AUX"&&
        t["dependentRole"].as_str().is_some_and(|r|r.starts_with("aux"))&&subject_start.is_some_and(|start|t["originalSpan"][0].as_u64().is_some_and(|a|a<start))&&
        t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("VerbForm=Fin")||v.contains("Mood="))).map(|t|t["tokenId"].clone()).collect::<Vec<_>>();
    // Follow only primary coordination to the sentence root. Embedded
    // complement/relative interrogatives cannot inherit an independent
    // owner request merely because the sentence contains a question mark.
    let mut at=row;let mut seen=std::collections::BTreeSet::new();
    let primary_root=loop{
        if at["predictedParent"].as_u64()==Some(0)||at["parentRelation"]=="root"{break Some(at["clauseId"].clone());}
        if !matches!(at["parentRelation"].as_str(),Some("conj"|"parataxis")){break None;}
        let Some(parent)=at["predictedParent"].as_u64()else{break None;};if !seen.insert(parent){break None;}
        let Some(next)=rows.iter().find(|r|r["clauseId"].as_u64()==Some(parent)&&r["sentence"]==row["sentence"])else{break None;};at=next;
    };
    let question=primary_root.as_ref().and_then(|root|contract["actualOriginalRequestSentenceSegments"].as_array().into_iter().flatten().find(|segment|segment["root"]==*root&&segment["questionPunctuation"]==true));
    let directive=row["directiveMorphology"]==true&&primary_root.is_some();
    let negative=row["negativeDirectiveSignal"]==true;
    let interrogative=primary_root.is_some()&&(question.is_some()||!local_wh.is_empty()||!inverted.is_empty());
    // A matrix volitional proposition and its addressed controlled
    // complement express one possible objective. The exact source-derived
    // controlled outcome is considered independently, while the matrix
    // remains its context and never a separate executable act.
    let volition=&graph["actualScopedPragmaticDemandGraph"];
    let controlled=volition["actualOriginalAddressedVolitionalOutcomeCandidates"].as_array().into_iter().flatten().find(|v|
        v["actualOriginalAddressedOutcomeClauseTokenId"]==*id&&v["actualDirectFirstPersonVolitionalOutcomeCandidate"]==true&&
        v["externalEffectsAuthorized"]==false&&volition["actualOriginalSourceSha256"].as_str().is_some_and(|pin|Some(pin)==original_linguistic_scope_digest(contract))&&
        v["actualOriginalOutcomePredicate"]["originalSpan"]==row["predicateSpan"]);
    let force=if negative{"negative-directive-constraint"}else if directive{"structural-directive"}else if interrogative{"structural-interrogative"}else if controlled.is_some(){"source-controlled-owner-volitional-outcome"}else if addressed{"addressed-content-with-unresolved-request-force"}else{"non-request-or-unresolved-force"};
    json!({"actualOriginalClauseId":id,"actualPrimaryClauseRoot":primary_root,"actualStructuralRequestForce":force,
        "actualPositiveOriginalRequestForceCandidate":!negative&&(directive||interrogative||controlled.is_some()),
        "actualOriginalControlledOwnerOutcome":controlled,
        "actualOriginalLocalInterrogativeTokenIds":local_wh,"actualOriginalAuxiliaryInversionTokenIds":inverted,
        "actualOriginalQuestionSegment":question,"actualSecondPersonParticipantAddressed":addressed,
        "actualAddressedParticipantNotAnInstructionByItself":true,"actualOriginalDirectiveMorphology":directive,
        "actualIntentOrAuthorityNotEstablishedByStructuralEvidenceAlone":true,"externalEffectsAuthorized":false})
}
pub fn requested_content_clauses(contract:&Value)->Vec<Value>{
    use std::collections::{BTreeMap,BTreeSet};
    let rows=contract["candidateObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let by_id=rows.iter().filter_map(|r|Some((r["clauseId"].as_u64()?,r))).collect::<BTreeMap<_,_>>();
    let token_by_id=tokens.iter().filter_map(|r|Some((r["tokenId"].as_u64()?,r))).collect::<BTreeMap<_,_>>();
    let verbal=|r:&Value|r["directiveMorphology"]==true||r["clauseId"].as_u64().and_then(|id|token_by_id.get(&id)).is_some_and(|t|matches!(t["partOfSpeech"].as_str(),Some("VERB"|"AUX")));
    let root=|r:&Value|r["predictedParent"].as_u64()==Some(0)||r["parentRelation"]=="root";
    let primary=|r:&Value|{let mut at=r;let mut seen=BTreeSet::new();loop{if root(at){return true;}if !matches!(at["parentRelation"].as_str(),Some("conj"|"parataxis")){return false;}let Some(parent)=at["predictedParent"].as_u64()else{return false;};if !seen.insert(parent){return false;}let Some(next)=by_id.get(&parent)else{return false;};if next["sentence"]!=r["sentence"]{return false;}at=next;}};
    let explicit=|r:&Value|original_clause_request_force(contract,r)["actualPositiveOriginalRequestForceCandidate"]==true;
    let requested=rows.iter().filter(|r|verbal(r)&&explicit(r)).filter_map(|r|r["clauseId"].as_u64()).collect::<BTreeSet<_>>();
    let inherited=|row:&Value|{
        let mut at=row;let mut seen=BTreeSet::new();
        loop{
            if at["negativeDirectiveSignal"]==true{return false;}
            let Some(id)=at["clauseId"].as_u64()else{return false;};if !seen.insert(id){return false;}if requested.contains(&id){return true;}
            if !matches!(at["parentRelation"].as_str(),Some("ccomp"|"xcomp"|"acl"|"acl:relcl"|"advcl"|"conj"|"parataxis")){return false;}
            let Some(parent)=at["predictedParent"].as_u64().and_then(|i|by_id.get(&i))else{return false;};if parent["sentence"]!=row["sentence"]{return false;}at=parent;
        }
    };
    let selected=rows.iter().filter(|r|verbal(r)&&r["negativeDirectiveSignal"]!=true&&if requested.is_empty(){primary(r)}else{inherited(r)}).cloned().collect::<Vec<_>>();
    if selected.is_empty(){rows.iter().filter(|r|root(r)&&r["negativeDirectiveSignal"]!=true).cloned().collect()}else{selected}
}
/// Reopen alternative original requested-content roles for read-only
/// evidence acquisition. Each candidate retains its original local
/// interpretation and exact canonical token identity. Alternative semantic
/// roles remain candidates, never a new executable owner instruction.
pub fn read_only_requested_content_hypotheses(contract:&Value)->Vec<Value>{
 use std::collections::{BTreeMap,BTreeSet};
 let mut primary=requested_content_clauses(contract);let original=contract["originalObjective"].as_str().unwrap_or("");
 let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let mut alternatives=BTreeMap::<[usize;2],Vec<Value>>::new();
 let span=|r:&Value,k:&str|->Option<[usize;2]>{let p:[usize;2]=serde_json::from_value(r[k].clone()).ok()?;original.get(p[0]..p[1])?;Some(p)};
 for reading in contract["alternativeStructuralReadings"].as_array().into_iter().flatten(){
  let local=reading["alternativeOriginalObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  let old=local.iter().filter_map(|r|Some((r["clauseId"].as_u64()?,r))).collect::<BTreeMap<_,_>>();
  let eligible=|r:&Value|r["negativeDirectiveSignal"]!=true&&r["alternativePredicatePartOfSpeech"]=="VERB";
  let direct=|r:&Value|eligible(r)&&(r["directiveMorphology"]==true||
    (r["parentRelation"]=="root"||r["predictedParent"]==0)&&r["semanticScopeAlternatives"]["actualOriginalSubjectRolePresent"]==false&&
     r["semanticScopeAlternatives"]["originalHeadMorphology"].as_str().is_some_and(|t|t.contains("VerbForm=Inf")||t.contains("Mood=Imp")));
  for row in local.iter().filter(|r|eligible(r)){
   let mut at=row;let mut visited=BTreeSet::new();let inherited=loop{if direct(at){break true;}if !eligible(at)||!matches!(at["parentRelation"].as_str(),Some("conj"|"parataxis")){break false;}let Some(parent)=at["predictedParent"].as_u64()else{break false;};if !visited.insert(parent){break false;}let Some(next)=old.get(&parent)else{break false;};at=next;};
   if !inherited{continue;}
   let Some(p)=span(row,"predicateSpan")else{continue;};let Some(t)=tokens.iter().find(|t|t["originalSpan"]==row["predicateSpan"]&&t["originalText"]==row["originalPredicate"])else{continue;};
   let Some(segment)=contract["actualOriginalRequestSentenceSegments"].as_array().into_iter().flatten().find(|seg|span(seg,"byteSpan").is_some_and(|q|q[0]<=p[0]&&q[1]>=p[1]))else{continue;};
   // The noun in an acquired interrogative subject must not become an
   // independent imperative merely because an alternative can tag it as a
   // verb. Preserve alternatives for the same actual asked predicate.
   if segment["questionPunctuation"]==true&&primary.iter().any(|r|span(r,"predicateSpan").zip(span(segment,"byteSpan")).is_some_and(|(a,z)|z[0]<=a[0]&&z[1]>=a[1]))&&
      !primary.iter().any(|r|span(r,"predicateSpan")==Some(p)){continue;}
   let mut proposal=row.clone();proposal["actualOriginalAlternativeLocalClauseId"]=row["clauseId"].clone();proposal["actualOriginalAlternativeLocalParent"]=row["predictedParent"].clone();proposal["clauseId"]=t["tokenId"].clone();proposal["sentence"]=segment["segment"].clone();
   let parent=row["predictedParent"].as_u64().unwrap_or(0);if parent==0{proposal["predictedParent"]=json!(0);}else if let Some(parent)=old.get(&parent).and_then(|r|tokens.iter().find(|t|t["originalSpan"]==r["predicateSpan"])){proposal["predictedParent"]=parent["tokenId"].clone();}
   proposal["actualReadOnlyCompetingSourceRequestHypothesis"]=json!(true);proposal["actualOriginalLexicalCategorySourceEvidence"]=json!(contract["actualOriginalLexicallyGroundedCompetingCategoryEvidence"].as_array().into_iter().flatten().filter(|r|r["actualOriginalSourceSpan"]==row["predicateSpan"]).collect::<Vec<_>>());
   proposal["actualIndependentActionAuthorityEstablished"]=json!(false);alternatives.entry(p).or_default().push(proposal);
  }
 }
 for (p,mut candidates) in alternatives{
  // Preserve all actual role readings. Prefer an explicit directive and a
  // source-attested lexical category, then independent argument coverage.
  // Never create another required request for the same original predicate.
  candidates.sort_by_key(|r|(std::cmp::Reverse(r["directiveMorphology"]==true),std::cmp::Reverse(r["actualOriginalLexicalCategorySourceEvidence"].as_array().map(Vec::len).unwrap_or(0)),std::cmp::Reverse(r["originalArgumentRoles"].as_array().map(Vec::len).unwrap_or(0))));
  let Some(mut candidate)=candidates.first().cloned()else{continue;};candidate["actualCompetingOriginalSourceRoleHypotheses"]=json!(candidates);
  if let Some(known)=primary.iter_mut().find(|r|span(r,"predicateSpan")==Some(p)){
   known["actualCompetingOriginalSourceRoleHypotheses"]=candidate["actualCompetingOriginalSourceRoleHypotheses"].clone();
  }else{primary.push(candidate);}
 }
 // A single original request may be misparsed into a matrix directive
 // plus an apparent secondary finite predicate. Independently acquired
 // structural alternatives sometimes attach the latter as an object of
 // the original matrix instead. Reconcile only exact same-sentence spans,
 // with no independent request force or coordination; retain the losing
 // parse as a dependent content hypothesis, never an omitted obligation.
 let mut consumed=BTreeSet::<[usize;2]>::new();let snapshot=primary.clone();
 for parent in &mut primary{
  if parent["directiveMorphology"]!=true||parent["negativeDirectiveSignal"]==true||original_clause_request_force(contract,parent)["actualPositiveOriginalRequestForceCandidate"]!=true{continue;}
  let Some(p)=span(parent,"predicateSpan")else{continue;};let Some(pid)=parent["clauseId"].as_u64()else{continue;};
  let parent_spans=parent["sourceSpans"].as_array().into_iter().flatten().filter_map(|x|serde_json::from_value::<[usize;2]>(x.clone()).ok()).collect::<BTreeSet<_>>();
  let alternative_rows=contract["alternativeStructuralReadings"].as_array().into_iter().flatten().filter_map(|reading|{
   let rows=reading["alternativeOriginalObligations"].as_array()?;let alt=rows.iter().find(|r|span(r,"predicateSpan")==Some(p)&&r["directiveMorphology"]==true&&r["negativeDirectiveSignal"]!=true&&r["alternativePredicatePartOfSpeech"]=="VERB")?;
   let spans=alt["sourceSpans"].as_array().into_iter().flatten().filter_map(|x|serde_json::from_value::<[usize;2]>(x.clone()).ok()).collect::<BTreeSet<_>>();if !parent_spans.is_subset(&spans){return None;}Some((reading,alt))
  }).collect::<Vec<_>>();
  let mut proposals=vec![];
  for child in snapshot.iter().filter(|r|r["predictedParent"].as_u64()==Some(pid)&&r["parentRelation"]=="parataxis"&&r["sentence"]==parent["sentence"]&&r["directiveMorphology"]!=true&&r["negativeDirectiveSignal"]!=true){
   let Some(q)=span(child,"predicateSpan")else{continue;};if q[0]<=p[1]||original_clause_request_force(contract,child)["actualPositiveOriginalRequestForceCandidate"]==true{continue;}
   let child_id=&child["clauseId"];if tokens.iter().any(|t|t["predictedParent"]==*child_id&&t["partOfSpeech"]=="CCONJ"&&t["dependentRole"]=="cc"){continue;}
   if child["semanticScopeAlternatives"]["actualOriginalSubjectRolePresent"]==true||child["semanticScopeAlternatives"]["originalFiniteAuxiliaryTokenIds"].as_array().is_some_and(|v|!v.is_empty()){continue;}
   let any_independent=contract["alternativeStructuralReadings"].as_array().into_iter().flatten().flat_map(|x|x["alternativeOriginalObligations"].as_array().into_iter().flatten()).any(|x|span(x,"predicateSpan")==Some(q)&&(x["directiveMorphology"]==true||x["negativeDirectiveSignal"]==true));if any_independent{continue;}
   for (reading,alt) in &alternative_rows{
    if reading["alternativeOriginalObligations"].as_array().is_some_and(|rs|rs.iter().any(|x|span(x,"predicateSpan")==Some(q))){continue;}
    let covers=alt["originalArgumentRoles"].as_array().is_some_and(|rs|rs.iter().any(|r|span(r,"originalSpan")==Some(q)&&r["role"].as_str().is_some_and(|v|matches!(v,"obj"|"object"|"iobj"|"obl:arg"))));if !covers{continue;}
    let same_original_content=child["sourceSpans"].as_array().into_iter().flatten().all(|x|alt["sourceSpans"].as_array().is_some_and(|ys|ys.contains(x)));if !same_original_content{continue;}
    proposals.push((q,child,*alt,*reading));
   }
  }
  if proposals.is_empty(){continue;}
  // Use one coherent alternative structural reading, not merged roles from
  // incompatible analyses. Choose coverage of exact dependent scopes and
  // distinct original argument spans, preserving all valid alternatives.
  let mut coverage=BTreeMap::<String,(BTreeSet<[usize;2]>,usize,&Value,&Value)>::new();
  for(q,_,alt,reading)in &proposals{let pin=hash(&serde_json::to_vec(reading).unwrap_or_default());let n=alt["originalArgumentRoles"].as_array().map(Vec::len).unwrap_or(0);let r=coverage.entry(pin).or_insert((BTreeSet::new(),n,*alt,*reading));r.0.insert(*q);}
  let Some((_,(selected,_,alternative,reading)))=coverage.into_iter().max_by_key(|(pin,(q,n,_,_))|(q.len(),*n,std::cmp::Reverse(pin.clone())))else{continue;};
  let previous=json!({"actualOriginalMatrixScopeSha256":hash(&serde_json::to_vec(parent).unwrap_or_default()),"actualOriginalMatrixPredicateSpan":parent["predicateSpan"],"actualOriginalPrimaryArgumentRoles":parent["originalArgumentRoles"],"actualOriginalPrimaryModifierHypotheses":parent["attachedModifierHypotheses"],"actualCompletePrimaryScopeRetainedInOriginalContract":true});parent["originalArgumentRoles"]=alternative["originalArgumentRoles"].clone();
  let mut modifiers=parent["attachedModifierHypotheses"].as_array().cloned().unwrap_or_default();for(q,child,_,source)in &proposals{if !selected.contains(q)||source!=&reading{continue;}for m in child["attachedModifierHypotheses"].as_array().into_iter().flatten(){if !modifiers.contains(m){modifiers.push(m.clone());}}}parent["attachedModifierHypotheses"]=json!(modifiers);
  parent["actualReadOnlyCompositionalArgumentScopeAlternatives"]=json!(proposals.iter().map(|(q,child,alt,source)|json!({"actualDependentOriginalPredicateSpan":q,"actualOriginalCompetingDependentContent":child,"actualOriginalMatrixArgumentAlternative":{"originalPredicate":alt["originalPredicate"],"predicateSpan":alt["predicateSpan"],"originalArgumentRoles":alt["originalArgumentRoles"],"sourceSpans":alt["sourceSpans"],"actualOriginalAlternativeReadingRetainedInContract":true},"actualOriginalAlternativeStructureDigest":hash(&serde_json::to_vec(source).unwrap_or_default()),"actualSelectedCoherentMatrixReading":selected.contains(q)&&source==&reading,"actualIndependentRequestForceAbsent":true,"actualOriginalDependentContentNotDiscarded":true,"externalEffectsAuthorized":false})).collect::<Vec<_>>());
  parent["actualOriginalSelectedCompositionalScopeReadingDigest"]=json!(hash(&serde_json::to_vec(&reading).unwrap_or_default()));parent["actualOriginalMatrixPrimaryReadingRetained"]=previous;parent["actualReadOnlyCompositionalArgumentOperationCandidate"]=json!(true);parent["actualIndependentActionAuthorityEstablished"]=json!(false);consumed.extend(selected);
 }
 primary.retain(|r|span(r,"predicateSpan").is_none_or(|p|!consumed.contains(&p)));
 primary.sort_by_key(|r|span(r,"predicateSpan").unwrap_or([usize::MAX,usize::MAX]));primary
}

/// Reconcile coordinated read-only content scopes using a single actual
/// structural reading, not a combination of unrelated predicate guesses.
/// Keep complete original spans and detached context as provenance; a
/// focus is a question candidate, not an executable instruction.
pub fn read_only_requested_focus_scopes(contract:&Value)->Vec<Value>{
 use std::collections::{BTreeMap,BTreeSet};
 let mut primary=read_only_requested_content_hypotheses(contract);
 let original=contract["originalObjective"].as_str().unwrap_or("");
 let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let span=|v:&Value|->Option<[usize;2]>{let p:[usize;2]=serde_json::from_value(v.clone()).ok()?;original.get(p[0]..p[1])?;Some(p)};
 let mut partitions=BTreeMap::<[usize;2],Vec<([usize;2],Value)>>::new();
 for reading in contract["alternativeStructuralReadings"].as_array().into_iter().flatten(){
  let local=reading["alternativeOriginalObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  for row in local.iter().filter(|r|r["alternativePredicatePartOfSpeech"]=="VERB"&&r["directiveMorphology"]==true&&r["negativeDirectiveSignal"]!=true){
   let Some(p)=span(&row["predicateSpan"])else{continue;};
   if !primary.iter().any(|r|span(&r["predicateSpan"])==Some(p)){continue;}
   let Some(pid)=row["clauseId"].as_u64()else{continue;};
   let mut siblings=local.iter().filter(|r|r["predictedParent"]==pid&&r["parentRelation"]=="conj"&&r["alternativePredicatePartOfSpeech"]=="VERB"&&r["directiveMorphology"]==true&&r["negativeDirectiveSignal"]!=true).filter_map(|r|{
    let q=span(&r["predicateSpan"])?;
    if q[0]<=p[1]||!primary.iter().any(|x|span(&x["predicateSpan"])==Some(q)){return None;}
    let cc=tokens.iter().filter(|t|t["partOfSpeech"]=="CCONJ"&&t["dependentRole"]=="cc"&&t["predictedParent"]==r["clauseId"]).filter_map(|t|span(&t["originalSpan"])).filter(|a|a[0]>=p[1]&&a[1]<=q[0]&&original.get(a[1]..q[0]).is_some_and(|s|s.trim().is_empty())).max_by_key(|a|a[0])?;
    Some((q,cc,r))
   }).collect::<Vec<_>>();
   if siblings.is_empty(){continue;}
   siblings.sort_by_key(|(q,_,_)|q[0]);
   let mut scopes=vec![(p,p[0],siblings[0].1[0],row)];
   for (i,(q,_,child)) in siblings.iter().enumerate(){
    let Some(end)=child["sourceSpans"].as_array().into_iter().flatten().filter_map(&span).map(|a|a[1]).max()else{scopes.clear();break;};
    scopes.push((*q,q[0],siblings.get(i+1).map(|x|x.1[0]).unwrap_or(end).min(end),*child));
   }
   if scopes.len()<2{continue;}
   let mut proposed=Vec::new();
   for (pred,begin,end,source) in scopes{
    let Some(raw)=original.get(begin..end)else{proposed.clear();break;};
    let exact=[begin,end-(raw.len()-raw.trim_end().len())];
    if exact[1]<pred[1]{proposed.clear();break;}
    let contains=|v:&Value|span(v).is_some_and(|a|a[0]>=exact[0]&&a[1]<=exact[1]);
    let mut scoped=source.clone();
    scoped["actualOriginalUnpartitionedReadOnlyScope"]=source.clone();
    let Some(canonical)=tokens.iter().find(|t|t["originalSpan"]==source["predicateSpan"])else{proposed.clear();break;};
    scoped["clauseId"]=canonical["tokenId"].clone();
    scoped["actualOriginalAlternativeLocalClauseId"]=source["clauseId"].clone();
    scoped["actualOriginalAlternativeLocalParent"]=source["predictedParent"].clone();
    if let Some(base)=primary.iter().find(|r|span(&r["predicateSpan"])==Some(pred)){
     scoped["sentence"]=base["sentence"].clone();
     scoped["predictedParent"]=base["predictedParent"].clone();
     scoped["actualCompetingOriginalSourceRoleHypotheses"]=base["actualCompetingOriginalSourceRoleHypotheses"].clone();
    }
    scoped["sourceSpans"]=json!(source["sourceSpans"].as_array().into_iter().flatten().filter(|v|contains(v)).cloned().collect::<Vec<_>>());
    scoped["originalArgumentRoles"]=json!(source["originalArgumentRoles"].as_array().into_iter().flatten().filter(|v|contains(&v["originalSpan"])).cloned().collect::<Vec<_>>());
    scoped["attachedModifierHypotheses"]=json!(source["attachedModifierHypotheses"].as_array().into_iter().flatten().filter(|v|contains(&v["token"]["originalSpan"])).cloned().collect::<Vec<_>>());
    if !scoped["originalArgumentRoles"].as_array().is_some_and(|v|!v.is_empty()){proposed.clear();break;}
    scoped["actualReadOnlyCompetingSourceRequestHypothesis"]=json!(true);
    scoped["actualOriginalCoordinatedReadOnlyFocusSpan"]=json!(exact);
    scoped["actualOriginalCoordinatedReadOnlyFocusContext"]=json!({"actualOriginalScopeSpan":source["sourceSentenceByteSpan"],"actualOriginalCoordinatedPredicates":siblings.iter().map(|(q,cc,_)|json!({"predicateSpan":q,"coordinationSpan":cc})).collect::<Vec<_>>(),"actualOriginalRootPredicateSpan":p,"actualSharedContextNotResolved":true,"externalEffectsAuthorized":false});
    proposed.push((pred,exact,scoped));
   }
   if proposed.len()<2{continue;}
   for (pred,exact,row) in proposed{partitions.entry(pred).or_default().push((exact,row));}
  }
 }

 // A question can contain a complete first interrogative followed by a
 // coordinated question whose preceding conditional is part of that
 // second question. Dependency parsers may attach the first question as
 // an adverbial clause and the conjunction to the conditional. Recover
 // this reading only from exact original structural spans.
 for segment in contract["actualOriginalRequestSentenceSegments"].as_array().into_iter().flatten().filter(|r|r["questionPunctuation"]==true){
  let Some(sentence)=span(&segment["byteSpan"])else{continue;};
  let Some(root)=primary.iter().find(|r|r["clauseId"]==segment["root"]).cloned()else{continue;};
  let Some(rp)=span(&root["predicateSpan"])else{continue;};
  let scoped_tokens=tokens.iter().filter(|t|span(&t["originalSpan"]).is_some_and(|p|p[0]>=sentence[0]&&p[1]<=sentence[1])).collect::<Vec<_>>();
  let interrogative=|t:&Value|t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("PronType=Int"));
  let finite=|t:&Value|t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("VerbForm=Fin"))&&matches!(t["partOfSpeech"].as_str(),Some("AUX"|"VERB"));
  for cc in scoped_tokens.iter().filter(|t|t["partOfSpeech"]=="CCONJ"&&t["dependentRole"]=="cc"){
   let Some(boundary)=span(&cc["originalSpan"])else{continue;};
   if boundary[1]>=rp[0]{continue;}
   let first=primary.iter().filter(|r|r["negativeDirectiveSignal"]!=true&&r["clauseId"]!=root["clauseId"]).filter_map(|r|{
    let pred=span(&r["predicateSpan"])?;let ss=r["sourceSpans"].as_array()?.iter().filter_map(&span).collect::<Vec<_>>();
    let a=ss.iter().map(|p|p[0]).min()?;let z=ss.iter().map(|p|p[1]).max()?;
    if a<sentence[0]||z>boundary[0]||pred[0]<a||pred[1]>z||!original.get(z..boundary[0]).is_some_and(|v|v.trim().is_empty()){return None;}
    if !scoped_tokens.iter().any(|t|span(&t["originalSpan"]).is_some_and(|p|p[0]>=a&&p[1]<=z)&&interrogative(t))||
       !scoped_tokens.iter().any(|t|span(&t["originalSpan"]).is_some_and(|p|p[0]>=a&&p[1]<=z)&&finite(t)){return None;}
    Some((pred,[a,z],r))
   }).collect::<Vec<_>>();
   let [(fp,first_span,first_row)]=first.as_slice()else{continue;};
   let conditional=primary.iter().filter(|r|r["clauseId"]==cc["predictedParent"]&&r["parentRelation"]=="advcl").filter_map(|r|{
    let ss=r["sourceSpans"].as_array()?.iter().filter_map(&span).collect::<Vec<_>>();
    let z=ss.iter().map(|p|p[1]).max()?;
    (z>boundary[1]&&z<rp[0]&&scoped_tokens.iter().any(|t|t["partOfSpeech"]=="SCONJ"&&t["dependentRole"]=="mark"&&t["predictedParent"]==r["clauseId"]&&span(&t["originalSpan"]).is_some_and(|p|p[0]>=boundary[1]&&p[1]<=z))).then_some((z,r))
   }).collect::<Vec<_>>();
   let condition_end=match conditional.as_slice(){[]=>boundary[1],[(z,_)]=>*z,_=>continue};
   let second_marker=scoped_tokens.iter().find(|t|span(&t["originalSpan"]).is_some_and(|p|p[0]>=condition_end&&p[1]<=rp[0])&&
     (interrogative(t)||(t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("PronType=Rel"))&&t["dependentRole"]=="mark"&&t["predictedParent"]==root["clauseId"])));
   let Some(marker)=second_marker else{continue;};let Some(ms)=span(&marker["originalSpan"])else{continue;};
   if !original.get(condition_end..ms[0]).is_some_and(|v|v.trim_matches(|c:char|c.is_whitespace()||c==','||c==';').is_empty()){continue;}
   if !scoped_tokens.iter().any(|t|span(&t["originalSpan"]).is_some_and(|p|p[0]>=ms[0]&&p[1]<=sentence[1])&&finite(t)){continue;}
   let Some(tail)=original.get(boundary[1]..sentence[1])else{continue;};
   let begin=boundary[1]+(tail.len()-tail.trim_start_matches(|c:char|c.is_whitespace()||c==',').len());
   let exact=[begin,sentence[1]-(tail.len()-tail.trim_end().len())];
   if exact[0]>=rp[0]||exact[1]<rp[1]{continue;}
   let first_markers=scoped_tokens.iter().filter(|t|span(&t["originalSpan"]).is_some_and(|p|p[0]>=first_span[0]&&p[1]<=first_span[1])&&interrogative(t)).collect::<Vec<_>>();
   let [first_marker]=first_markers.as_slice()else{continue;};
   for (pred,focus,source,own_marker,conditional_scopes) in [(*fp,*first_span,*first_row,**first_marker,Vec::<&Value>::new()),(rp,exact,&root,*marker,conditional.iter().map(|(_,r)|*r).collect::<Vec<_>>())]{
    let contains=|v:&Value|span(v).is_some_and(|p|p[0]>=focus[0]&&p[1]<=focus[1]);
    if !contains(&own_marker["originalSpan"]){continue;}
    let mut scoped=source.clone();
    scoped["actualOriginalUnpartitionedReadOnlyScope"]=source.clone();
    scoped["sourceSpans"]=json!(scoped_tokens.iter().filter(|v|contains(&v["originalSpan"])).map(|v|v["originalSpan"].clone()).collect::<Vec<_>>());
    scoped["originalArgumentRoles"]=json!(source["originalArgumentRoles"].as_array().into_iter().flatten().filter(|v|contains(&v["originalSpan"])).cloned().collect::<Vec<_>>());
    scoped["attachedModifierHypotheses"]=json!(source["attachedModifierHypotheses"].as_array().into_iter().flatten().filter(|v|contains(&v["token"]["originalSpan"])).cloned().collect::<Vec<_>>());
    scoped["actualReadOnlyCompetingSourceRequestHypothesis"]=json!(true);
    scoped["actualOriginalCoordinatedReadOnlyFocusSpan"]=json!(focus);
    scoped["actualOriginalCoordinatedReadOnlyFocusContext"]=json!({"actualOriginalScopeSpan":sentence,"actualOriginalInterrogativeToken":own_marker,"actualOriginalCoordinationSpan":boundary,"actualOriginalPreposedConditionalScopes":conditional_scopes,"actualSharedContextNotResolved":true,"externalEffectsAuthorized":false});
    partitions.entry(pred).or_default().push((focus,scoped));
   }
  }
 }
 // Do not collapse genuinely competing boundaries. Every selected focus
 // has a coordinated predicate and a source-attested conjunction, and
 // conflicting projections leave the existing broader scope untouched.
 for row in &mut primary {
  let Some(p)=span(&row["predicateSpan"])else{continue;};
  let Some(candidates)=partitions.get(&p)else{continue;};
  let bounds=candidates.iter().map(|(a,_)|*a).collect::<BTreeSet<_>>();
  if bounds.len()!=1{continue;}
  let Some((_,best))=candidates.iter().max_by_key(|(_,r)|r["originalArgumentRoles"].as_array().map(Vec::len).unwrap_or(0))else{continue;};
  *row=best.clone();
 }
 let contained=primary.iter().filter_map(|r|Some((span(&r["actualOriginalCoordinatedReadOnlyFocusSpan"])?,r["actualOriginalCoordinatedReadOnlyFocusContext"]["actualOriginalPreposedConditionalScopes"].as_array()?.clone()))).collect::<Vec<_>>();
 for row in &mut primary {
  if row["actualOriginalCoordinatedReadOnlyFocusSpan"].is_array()||row["negativeDirectiveSignal"]==true||row["parentRelation"]!="advcl"{continue;}
  let Some(p)=span(&row["predicateSpan"])else{continue;};
  for (focus,conditions) in &contained {
   if p[0]>=focus[0]&&p[1]<=focus[1]&&conditions.iter().any(|r|r["predicateSpan"]==row["predicateSpan"]&&r["clauseId"]==row["clauseId"]){
    row["actualContainedOriginalReadOnlyFocusModifier"]=json!({"actualOriginalEnclosingFocusSpan":focus,"actualExactOriginalModifierPredicateSpan":p,"actualRetainedConditionalContextOnly":true,"externalEffectsAuthorized":false});
   }
  }
 }
 primary
}

/// An explicit original topic/speech-frame before a question is discourse
/// context, not a second lexical question. Recover an independently
/// finite/interrogative suffix from its original token attachments. This
/// is a read-only focus hypothesis, never authority to discard the prefix
/// or decide a world fact.
pub fn read_only_prefatory_scope(original:&str,tokens:&[Value])->Option<Value>{
 let bounds=|t:&Value|->Option<[usize;2]>{let p:[usize;2]=serde_json::from_value(t["originalSpan"].clone()).ok()?;if original.get(p[0]..p[1])?!=t["originalText"].as_str()?{return None;}Some(p)};
 if !original.trim_end().ends_with(['?','？'])||tokens.is_empty()||tokens.iter().any(|t|bounds(t).is_none()){return None;}
 let finite=|t:&Value|matches!(t["partOfSpeech"].as_str(),Some("AUX"|"VERB"))&&t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("VerbForm=Fin")||v.contains("Mood=Imp"));
 let mut candidates=Vec::new();
 for marker in tokens.iter().filter(|t|t["partOfSpeech"]=="PUNCT"&&matches!(t["originalText"].as_str(),Some(":"|"："|","|"，"))){
  let p=bounds(marker)?;let prior=tokens.iter().filter(|t|bounds(t).is_some_and(|[_,z]|z<=p[0])).collect::<Vec<_>>();if prior.is_empty()||prior.iter().any(|t|finite(t)||t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("Polarity=Neg")||v.contains("Mood=Imp"))){continue;}
  let after=tokens.iter().filter(|t|bounds(t).is_some_and(|[a,_]|a>=p[1])).collect::<Vec<_>>();let Some(first)=after.first()else{continue;};
  let interrogative=first["observedStructuralTag"].as_str().is_some_and(|v|v.contains("PronType=Int")||v.contains("PronType=Rel"))&&matches!(first["partOfSpeech"].as_str(),Some("PRON"|"DET"|"ADV"|"ADJ"));
  if !interrogative||!after.iter().any(|t|finite(t)){continue;}
  // A nominal/participial original topic with a following interrogative has
  // an explicit focus transition even if the primary parser attached the
  // question to the topic noun. Preserve the actual cross-boundary edge.
  let ids=after.iter().filter_map(|t|t["tokenId"].as_u64()).collect::<std::collections::BTreeSet<_>>();
  let entries=after.iter().filter(|t|t["predictedParent"].as_u64().is_some_and(|h|h==0||!ids.contains(&h))&&t["partOfSpeech"]!="PUNCT").collect::<Vec<_>>();
  let [matrix]=entries.as_slice()else{continue;};
  let begin=bounds(first)?[0];let end=after.iter().filter_map(|t|bounds(t)).map(|p|p[1]).max()?;
  candidates.push(json!({"schema":"asterion.control.original-read-only-discourse-focus/1","actualOriginalPrefatorySpan":[bounds(prior[0])?[0],p[0]],"actualOriginalFramingPunctuationSpan":p,"actualOriginalInterrogativeFocusSpan":[begin,end],"actualOriginalTopicTokenIds":prior.iter().map(|t|t["tokenId"].clone()).collect::<Vec<_>>(),"actualOriginalFocusedTokenIds":ids,"actualExactOriginalInterrogativeMarker":first,"actualExactOriginalFocusEntryToken":matrix,"actualOriginalTopicRetainedAsContext":true,"actualOriginalCompleteMeaningEstablished":false,"externalEffectsAuthorized":false}));
 }
 if candidates.len()==1{candidates.pop()}else{None}
}

/// Reconstruct multiple independently finite interrogative arms from exact
/// punctuation/coordination and subject/determiner roles. This uses the
/// original token boundaries even when the learned dependency root is a
/// preceding topic. Do not assign a preceding conditional to the wrong
/// question; ambiguous subordinate coordination remains unpartitioned.
pub fn read_only_interrogative_arms(original:&str,tokens:&[Value])->Option<Value>{
 let bounds=|t:&Value|->Option<[usize;2]>{let p:[usize;2]=serde_json::from_value(t["originalSpan"].clone()).ok()?;if original.get(p[0]..p[1])?!=t["originalText"].as_str()?{return None;}Some(p)};
 if !original.trim_end().ends_with(['?','？'])||tokens.iter().any(|t|bounds(t).is_none()){return None;}
 let frame=read_only_prefatory_scope(original,tokens);
 let begin=frame.as_ref().and_then(|f|f["actualOriginalInterrogativeFocusSpan"][0].as_u64()).map(|v|v as usize).unwrap_or_else(||original.len()-original.trim_start().len());
 let local=tokens.iter().filter(|t|bounds(t).is_some_and(|p|p[0]>=begin)).collect::<Vec<_>>();
 let wh=|n:&Value|n["observedStructuralTag"].as_str().is_some_and(|t|t.contains("PronType=Int")||t.contains("PronType=Rel"))&&matches!(n["partOfSpeech"].as_str(),Some("PRON"|"ADV"|"DET"|"ADJ"));
 let finite=|n:&Value|matches!(n["partOfSpeech"].as_str(),Some("VERB"|"AUX"))&&n["observedStructuralTag"].as_str().is_some_and(|t|t.contains("VerbForm=Fin")||t.contains("Mood=Ind")||t.contains("Mood=Sub"));
 let separator=|n:&Value|n["partOfSpeech"]=="PUNCT"&&matches!(n["originalText"].as_str(),Some(","|"，"|";"|"；"))||n["partOfSpeech"]=="CCONJ"&&n["dependentRole"]=="cc";
 if local.first().is_none_or(|t|!wh(t)){return None;}
 let mut starts=vec![(0usize,0usize)];
 for i in 1..local.len(){if !wh(local[i]){continue;}let mut cut=i;while cut>0&&separator(local[cut-1]){cut-=1;}if cut==i||cut<=starts.last()?.0{continue;}
  // A conditional or relative scope after a conjunction is not separated
  // merely because another wh form follows its closing comma.
  let previous=starts.last()?.0;let between=&local[previous..cut];
  if between.iter().enumerate().any(|(j,n)|n["partOfSpeech"]=="SCONJ"&&n["dependentRole"]=="mark"&&between[..j].iter().any(|t|t["partOfSpeech"]=="CCONJ"&&t["dependentRole"]=="cc")){return None;}
  starts.push((i,cut));
 }
 if starts.len()<2{return None;}
 let mut arms=Vec::new();let mut gaps=Vec::new();
 for (i,(a,_)) in starts.iter().enumerate(){let end=starts.get(i+1).map(|p|p.1).unwrap_or(local.len());if *a>=end{return None;}
  let segment=&local[*a..end];if !segment.iter().any(|n|finite(n))||segment.iter().filter(|n|wh(n)).count()!=1{return None;}
  let start=bounds(segment[0])?[0];let finish=bounds(segment.last()?)?[1];let raw=original.get(start..finish)?;
  let marker=segment[0];arms.push(json!({"actualOriginalArmSpan":[start,finish],"actualExactOriginalArmText":raw,"actualOriginalInterrogativeToken":marker,"actualOriginalFinitePredicateTokens":segment.iter().filter(|n|finite(n)).collect::<Vec<_>>(),"actualIndependentOriginalMeaningStillRequired":true}));
  if let Some((next,_))=starts.get(i+1){gaps.push(json!({"originalSpan":[finish,bounds(local[*next])?[0]],"actualExactCoordinationTokens":&local[end..*next]}));}
 }
 Some(json!({"schema":"asterion.control.original-read-only-interrogative-arms/1","actualOriginalPrefatoryDiscourseScope":frame,"actualOriginalInterrogativeArms":arms,"actualOriginalSeparators":gaps,"actualOriginalTopicContextPreserved":true,"actualOriginalCompleteMeaningEstablished":false,"externalEffectsAuthorized":false}))
}

/// Reopen an adnominal attachment where the exact marked finite clause has
/// its own subject and a source-attested clausal operator. A case/marker
/// tagging error must not turn a whole temporal dependency into a noun
/// description. The projected dependency remains an explicitly attributed
/// source hypothesis; no event occurrence or logical guarantee is inferred.
pub fn recover_marked_subordinate_projection(model:&StructureModel,original:&str,graph:&Value)->Result<Option<Value>>{
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};
 let span=|n:&Value|->Option<[usize;2]>{let p:[usize;2]=serde_json::from_value(n["byteSpan"].clone()).ok()?;if original.get(p[0]..p[1])?!=n["surface"].as_str()?{return None;}Some(p)};
 if nodes.iter().any(|n|span(n).is_none()){return Ok(None);}
 let roots=nodes.iter().filter(|n|n["head"]==0&&n["partOfSpeech"]=="VERB").collect::<Vec<_>>();let [matrix]=roots.as_slice()else{return Ok(None);};let mid=matrix["id"].as_u64().unwrap_or(0);
 let finite=|n:&Value|matches!(n["partOfSpeech"].as_str(),Some("VERB"|"AUX"))&&n["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Fin")||t.contains("Mood=Ind"));
 let mut recovered=Vec::new();
 for sub in nodes.iter().filter(|n|n["partOfSpeech"]=="VERB"&&matches!(n["relation"].as_str(),Some("acl"|"acl:relcl"))&&n["head"]!=mid){
  let Some(sid)=sub["id"].as_u64()else{continue;};let Some(nominal)=nodes.iter().find(|n|n["id"]==sub["head"]&&n["head"]==mid&&matches!(n["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"|"PRON"))&&matches!(n["relation"].as_str(),Some("nsubj"|"obj"|"iobj"|"obl")))else{continue;};
  let subjects=nodes.iter().filter(|n|n["head"]==sid&&n["relation"]=="nsubj").collect::<Vec<_>>();let [subject]=subjects.as_slice()else{continue;};
  if sub["relation"]=="acl:relcl"&&nodes.iter().any(|n|n["head"]==sid&&n["tag"].as_str().is_some_and(|t|t.contains("PronType=Rel"))){continue;}
  if !finite(sub)&&!nodes.iter().any(|n|n["head"]==sid&&n["relation"]=="aux"&&finite(n)){continue;}
  let Some(ns)=span(nominal)else{continue;};let Some(ss)=span(subject)else{continue;};let Some(vs)=span(sub)else{continue;};
  if ns[1]>=ss[0]||ss[1]>vs[0]{continue;}
  let marker_candidates=nodes.iter().filter(|n|matches!(n["partOfSpeech"].as_str(),Some("SCONJ"|"ADP"|"ADV"))&&
      (n["head"]==sid&&n["relation"]=="mark"||n["head"]==subject["id"]&&n["relation"]=="case")&&
      span(n).is_some_and(|m|m[0]>=ns[1]&&m[1]<=ss[0]&&original.get(m[1]..ss[0]).is_some_and(|v|v.trim().is_empty()))).collect::<Vec<_>>();
  let [marker]=marker_candidates.as_slice()else{continue;};let Some(ms)=span(marker)else{continue;};let Some(marker_id)=marker["id"].as_u64()else{continue;};
  // Every token between the nominal and marker must be an actual attached
  // adverbial modifier of that clause or marker. Retain the original
  // attachments explicitly, and never drop an intervening relative pronoun.
  let modifiers=nodes.iter().filter(|n|span(n).is_some_and(|p|p[0]>=ns[1]&&p[1]<=ms[0])&&n["partOfSpeech"]!="PUNCT").collect::<Vec<_>>();
  if modifiers.iter().any(|n|n["partOfSpeech"]!="ADV"||n["relation"]!="advmod"||!(n["head"]==sid||n["head"]==marker_id)){continue;}
  let mut projected=graph.clone();let Some(rows)=projected["tokens"].as_array_mut()else{continue;};
  let mut changed=Vec::new();for n in rows{let old=n.clone();if n["id"]==sid{n["head"]=json!(mid);n["relation"]=json!("advcl");}else if n["id"]==marker_id{n["head"]=json!(sid);n["relation"]=json!("mark");}else if modifiers.iter().any(|m|m["id"]==n["id"]){n["head"]=json!(marker_id);n["relation"]=json!("advmod");}if *n!=old{changed.push(json!({"actualOriginalToken":old,"actualRecoveredDependencyToken":n}));}}
  let scope=crate::conceptual_roles::structural_scope(model,&projected,original,0)?;
  let marker=scope["scopeEdges"].as_array().into_iter().flatten().find(|e|e["parentClauseTokenId"]==mid&&e["childClauseTokenId"]==sid&&e["actualPredictedAttachment"]=="advcl").and_then(|e|e["originalOperatorMarkers"].as_array()).and_then(|a|a.iter().find(|m|m["originalMarker"]["tokenId"]==marker_id));
  let Some(marker)=marker else{continue;};let kinds=marker["candidateOperatorMeanings"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  if kinds.is_empty()||kinds.iter().any(|k|!matches!(k.as_str(),Some("main-before-subordinate"|"subordinate-before-main"|"temporal-overlap"|"temporal-association"|"conditional-trigger"|"necessary-condition"|"exception-condition"|"subordinate-reported-explanation"|"reported-contrast"))){continue;}
  projected["actualMarkedSubordinateScopeProjectionEvidence"]=json!({"actualOriginalSourceSha256":hash(original.as_bytes()),"actualOriginalGraphSha256":hash(graph.to_string().as_bytes()),"actualOriginalFiniteMatrixPredicate":matrix,"actualOriginalNominalParent":nominal,"actualOriginalIndependentSubordinateSubject":subject,"actualOriginalClausalOperator":marker,"actualRecoveredExactDependencyChanges":changed,"actualOriginalNominalAttachmentPreservedAsAlternative":true,"actualOriginalClausalScopeProjectionNotEventTruth":true,"externalEffectsAuthorized":false});
  projected["actualProjectedOriginalStructuralScope"]=scope;
  // The original parser's frame summaries were not recomputed. Keep them
  // as source evidence without advertising a stale projected frame list.
  if let Some(fields)=projected.as_object_mut(){if let Some(frames)=fields.remove("frames"){fields.insert("actualUnprojectedOriginalFrameInventory".into(),frames);}}
  recovered.push(projected);
 }
 if recovered.len()==1{Ok(recovered.pop())}else{Ok(None)}
}
/// Project an exact nominal focus construction onto the predicate whose
/// relative argument it supplies. The original matrix, grammatical
/// expletive and relative marker remain proof units; no source word or
/// lexical argument is invented. Focus alone does not establish exclusivity,
/// an asserted event's occurrence, or a correction of any retained fact.
pub fn focused_relative_predication(model:&StructureModel,original:&str,graph:&Value)->Option<Value>{
 if graph["originalSha256"]!=hash(original.as_bytes()){return None;}
 let rows=graph["tokens"].as_array()?;let mut identities=BTreeSet::new();let mut spans=Vec::new();
 for r in rows{let id=r["id"].as_u64()?;if id==0||!identities.insert(id){return None;}let(a,z)=r["byteSpan"][0].as_u64().zip(r["byteSpan"][1].as_u64())?;if a>=z||original.get(a as usize..z as usize)!=r["surface"].as_str(){return None;}spans.push((a as usize,z as usize));}
 spans.sort();let mut end=0;for(a,z)in spans{if a<end||!original.get(end..a)?.chars().all(char::is_whitespace){return None;}end=z;}if !original.get(end..)?.chars().all(char::is_whitespace){return None;}
 let roots=rows.iter().filter(|n|n["head"]==0).collect::<Vec<_>>();let [focus]=roots.as_slice()else{return None;};if !matches!(focus["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"|"PRON")){return None;}
 let f=focus["id"].as_u64()?;let kids=|i:u64|rows.iter().filter(move|r|r["head"].as_u64()==Some(i));let children=kids(f).collect::<Vec<_>>();
 let copulas=children.iter().copied().filter(|r|r["relation"]=="cop"&&r["partOfSpeech"]=="AUX"&&r["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Fin"))).collect::<Vec<_>>();
 let [cop]=copulas.as_slice()else{return None;};let cop_id=cop["id"].as_u64()?;let aux=cop["surface"].as_str()?.to_lowercase();
 let lemma=match model.language.as_str(){"en"=>"be","fr"=>"être","de"=>"sein",_=>return None};
 if aux!=lemma&&!model.semantic.as_ref()?.lemmas(&aux).iter().any(|v|v==lemma){return None;}
 let expletives=children.iter().copied().filter(|r|r["partOfSpeech"]=="PRON"&&(r["relation"]=="expl:subj"||model.language=="en"&&r["relation"]=="nsubj"&&r["surface"].as_str().is_some_and(|v|v.eq_ignore_ascii_case("it"))&&r["tag"].as_str().is_some_and(|v|v.contains("PronType=Prs")))).collect::<Vec<_>>();
 let [expletive]=expletives.as_slice()else{return None;};let ex=expletive["id"].as_u64()?;
 let relatives=children.iter().copied().filter(|r|r["relation"]=="acl:relcl"&&r["partOfSpeech"]=="VERB").collect::<Vec<_>>();
 let [predicate]=relatives.as_slice()else{return None;};let p=predicate["id"].as_u64()?;
 let markers=kids(p).filter(|r|r["partOfSpeech"]=="PRON"&&r["tag"].as_str().is_some_and(|v|v.contains("PronType=Rel"))&&matches!(r["relation"].as_str(),Some("nsubj"|"obj"|"iobj"))).collect::<Vec<_>>();
 let [marker]=markers.as_slice()else{return None;};let m=marker["id"].as_u64()?;let role=marker["relation"].as_str()?;
 if kids(p).any(|n|n["id"]!=json!(m)&&n["relation"]==role){return None;}
 let removed=BTreeSet::from([cop_id,ex,m]);if removed.iter().any(|id|kids(*id).next().is_some()){return None;}
 if children.iter().any(|n|!matches!(n["relation"].as_str(),Some("cop"|"expl:subj"|"nsubj"|"acl:relcl"|"det"|"amod"|"compound"|"flat"|"nummod"|"nmod:poss"|"punct"))){return None;}
 let mut projected=graph.clone();let mut tokens=Vec::new();
 for r in rows{let id=r["id"].as_u64()?;if removed.contains(&id){continue;}let mut n=r.clone();if id==p{n["head"]=json!(0);n["relation"]=json!("root");}else if id==f{n["head"]=json!(p);n["relation"]=json!(role);}else if n["head"]==json!(f)&&n["relation"]=="punct"{n["head"]=json!(p);}tokens.push(n);}
 let kept=tokens.iter().filter_map(|n|n["id"].as_u64()).collect::<BTreeSet<_>>();
 if !removed.is_disjoint(&kept)||removed.union(&kept).copied().collect::<BTreeSet<_>>()!=identities||tokens.iter().any(|n|n["head"]!=0&&!n["head"].as_u64().is_some_and(|i|kept.contains(&i))){return None;}
 projected["root"]=json!(p);projected["tokens"]=json!(tokens);
 if let Some(fields)=projected.as_object_mut(){if let Some(frames)=fields.remove("frames"){fields.insert("actualUnprojectedOriginalFrameInventory".into(),frames);}}
 projected["actualOriginalFocusedRelativePredicateProjection"]=json!({"actualOriginalGraphSha256":hash(graph.to_string().as_bytes()),"actualOriginalFocusedNominal":focus,"actualOriginalRelativePredicate":predicate,"actualOriginalRelativeArgumentMarker":marker,"actualOriginalFiniteMatrixCopula":cop,"actualOriginalMatrixExpletive":expletive,"actualFocusedOriginalArgumentRole":role,"actualOriginalGrammaticalFocusTokenIds":removed,"actualAllOriginalTokenIds":identities,"actualOriginalSourceSha256":hash(original.as_bytes()),"actualNoSourceTokenInvented":true,"actualOriginalFocusDoesNotProveExclusiveActorOrEvent":true,"actualOriginalFocusInterpretationNotExternallyQualified":true});
 Some(projected)
}

#[cfg(test)]mod read_only_compositional_scope_tests{
 use super::*;
 #[test]fn read_only_compositional_scope_preserves_independent_force_and_exact_dependent_content(){
  let original="List painted panels.";let spans=json!([[0,4],[5,12],[13,19],[19,20]]);
  let tokens=json!([{"tokenId":1,"originalSpan":[0,4],"originalText":"List","partOfSpeech":"VERB","observedStructuralTag":"VERB|Mood=Imp|VerbForm=Fin","dependentRole":"root","predictedParent":0},{"tokenId":2,"originalSpan":[5,12],"originalText":"painted","partOfSpeech":"VERB","observedStructuralTag":"VERB|Mood=Ind|VerbForm=Fin","dependentRole":"parataxis","predictedParent":1},{"tokenId":3,"originalSpan":[13,19],"originalText":"panels","partOfSpeech":"NOUN","observedStructuralTag":"NOUN","dependentRole":"obj","predictedParent":2}]);
  let root=json!({"clauseId":1,"sentence":1,"originalPredicate":"List","predicateSpan":[0,4],"predictedParent":0,"parentRelation":"root","directiveMorphology":true,"negativeDirectiveSignal":false,"originalArgumentRoles":[{"role":"parataxis","originalSpan":[5,12],"originalText":"painted"}],"sourceSpans":spans,"semanticScopeAlternatives":{"actualOriginalSubjectRolePresent":false,"originalFiniteAuxiliaryTokenIds":[]}});
  let child=json!({"clauseId":2,"sentence":1,"originalPredicate":"painted","predicateSpan":[5,12],"predictedParent":1,"parentRelation":"parataxis","directiveMorphology":false,"negativeDirectiveSignal":false,"sourceSpans":[[5,12],[13,19]],"originalArgumentRoles":[{"role":"obj","originalSpan":[13,19],"originalText":"panels"}],"semanticScopeAlternatives":{"actualOriginalSubjectRolePresent":false,"originalFiniteAuxiliaryTokenIds":[]}});
  let mut alternative=root.clone();alternative["alternativePredicatePartOfSpeech"]=json!("VERB");alternative["originalArgumentRoles"]=json!([{"role":"obj","originalSpan":[5,12],"originalText":"painted"},{"role":"obj","originalSpan":[13,19],"originalText":"panels"}]);
  let mut contract=json!({"originalObjective":original,"originalSha256":hash(original.as_bytes()),"candidateObligations":[root,child],"sourceTokens":tokens,"actualOriginalRequestSentenceSegments":[{"root":1,"segment":1,"byteSpan":[0,20],"questionPunctuation":false}],"alternativeStructuralReadings":[{"alternativeOriginalObligations":[alternative],"sourceSentenceByteSpan":[0,20]}]});
  let result=read_only_requested_content_hypotheses(&contract);assert_eq!(result.len(),1);assert_eq!(result[0]["originalPredicate"],"List");assert_eq!(result[0]["actualReadOnlyCompositionalArgumentOperationCandidate"],true);assert_eq!(result[0]["actualReadOnlyCompositionalArgumentScopeAlternatives"][0]["actualDependentOriginalPredicateSpan"],json!([5,12]));assert_eq!(result[0]["actualReadOnlyCompositionalArgumentScopeAlternatives"][0]["actualSelectedCoherentMatrixReading"],true);assert_eq!(result[0]["actualIndependentActionAuthorityEstablished"],false);
  contract["candidateObligations"][1]["directiveMorphology"]=json!(true);contract["candidateObligations"][1]["parentRelation"]=json!("conj");let independent=read_only_requested_content_hypotheses(&contract);assert_eq!(independent.len(),2);assert!(independent.iter().any(|r|r["predicateSpan"]==json!([5,12])));
 }
}
