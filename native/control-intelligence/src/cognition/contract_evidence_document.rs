//! Compose a new knowledge/document artifact from independently settled original
//! service Work. Reconstruct the selected field from the same immutable read
//! definitions and receipts; use no inferred or synthetic service result.
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use super::{contract_source,source_work_skill};
type R<T> = Result<T, String>;
fn sha(s: &str) -> String { asterion_store::persistence::hash(s.as_bytes()) }
fn st<'a>(v: &'a Value,k: &str) -> R<&'a str> {
    v[k].as_str().filter(|s| !s.is_empty()).ok_or_else(|| format!("E_TYPE: missing settled evidence {k}"))
}
fn pin(s:&str)->bool { s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()) }
fn cancelled(c:&AtomicBool)->R<()> {
    if c.load(Ordering::Acquire) { Err("E_CANCELLED: original evidence document".into()) } else { Ok(()) }
}
fn heading(blocks:&mut Vec<Value>,level:u8,text:impl Into<String>) {
    blocks.push(json!({"kind":"heading","level":level,"text":text.into()}));
}
fn paragraph(blocks:&mut Vec<Value>,text:impl Into<String>) {
    blocks.push(json!({"kind":"paragraph","text":text.into()}));
}
fn report_text(value:&Value)->String {
    // JSON quoting retains whitespace/control escapes rather than introducing
    // hidden lines or active markup into the editable report.
    value.to_string()
}
#[derive(Clone)]
struct Evidence { row: Value, family: String }
fn locate_field(
    result:&Value, history:&[Value], definition:&Value,
    step:usize, pointer:&str, field_name:&str, supplied:&Value, kind:&str,
    run_id:&str, result_pin:&str,
)->R<Evidence> {
    let source=history.get(step).ok_or("E_INTEGRITY: source read position")?;
    let exact=&source["approvedConcreteRead"];
    let receipt=&source["observation"];
    let response:Value=serde_json::from_str(st(receipt,"payloadJson")?).map_err(|_|"E_TYPE: original response envelope")?;
    if result["sourceReceiptDigests"].get(step)!=Some(&receipt["payloadSha256"]) {
        return Err("E_INTEGRITY: result-to-source receipt changed".into());
    }
    let raw=st(&response,"responseText")?;
    let body:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original response document")?;
    if body.pointer(pointer)!=Some(supplied) || sha(raw)!=st(&response,"responseSha256")? {
        return Err("E_INTEGRITY: original selected field value changed".into());
    }
    let op_id=st(&definition["steps"][step],"operationId")?;
    let family=sha(&json!([definition["contractSha256"],definition["origin"],op_id,pointer,kind]).to_string());
    let mut row=json!({
        "workId":run_id,"workResultPin":result_pin,
        "fieldName":field_name,"value":supplied,"valueType":kind,
        "fieldFamilyDigest":family,
        "contractSha256":definition["contractSha256"],"definitionDigest":definition["definitionDigest"],
        "serviceOrigin":definition["origin"],"operationId":op_id,
        "readStep":step,"originalPointer":pointer,"originalUri":exact["url"],
        "requestSha256":exact["request_digest"],"responseSha256":response["responseSha256"],
        "sourceReceiptDigest":receipt["payloadSha256"],"observedOnly":true
    });
    row["rowDigest"]=json!(sha(&row.to_string()));
    Ok(Evidence { row, family })
}
fn evidence(q:&Value,c:&AtomicBool)->R<Vec<Evidence>> {
    let runs=q["selectedRuns"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: select settled original Work results")?;
    let mut seen=BTreeSet::new();
    let mut out=Vec::new();
    for r in runs {
        cancelled(c)?;
        let id=st(r,"workId")?;
        let result_pin=st(r,"resultPin")?;
        if !seen.insert(id) || id.len()>128 || !pin(result_pin) || r["settledWorkRevalidated"]!=true {
            return Err("E_SCOPE: exact separately selected settled results required".into());
        }
        let query=&r["contractQuery"];
        let result=contract_source::step(query,c)?;
        let expected=&r["expectedNativeResult"];
        if result!=*expected || result["state"]!="observed-original-service-result" || result["externalEffectsAuthorized"]!=false || result["observedOnly"]!=true {
            return Err("E_INTEGRITY: settled service result no longer reconstructs from original read receipts".into());
        }
        let def=&result["sourceBoundReadDefinition"];
        let history=query["observations"].as_array().ok_or("E_TYPE: settled exact reads")?;
        let output=&def["output"];
        if output["kind"]=="observed-field-bundle" {
            for field in output["fields"].as_array().ok_or("E_TYPE: settled selected output fields")? {
                let name=st(field,"name")?;
                let pointer=st(field,"pointer")?;
                let step=field["step"].as_u64().ok_or("E_INTEGRITY: selected field's read")? as usize;
                let value=result["selectedOriginalValue"].get(name).ok_or("E_INTEGRITY: selected field value")?;
                let evidence=&result["fieldEvidence"][name];
                if evidence["step"].as_u64()!=Some(step as u64) || evidence["pointer"]!=pointer || evidence["sourceReceiptDigest"]!=result["sourceReceiptDigests"][step] {
                    return Err("E_INTEGRITY: selected field provenance differs".into());
                }
                out.push(locate_field(&result,history,def,step,pointer,name,value,st(field,"type")?,id,result_pin)?);
            }
        } else {
            let pointer=output["pointer"].as_str().ok_or("E_INTEGRITY: exact output pointer")?;
            let name=if pointer.is_empty(){st(output,"fieldName")?}else{pointer.rsplit('/').next().filter(|v|!v.is_empty()).ok_or("E_INTEGRITY: output name")?};
            let step=history.len().checked_sub(1).ok_or("E_EVIDENCE: missing settled original reads")?;
            out.push(locate_field(&result,history,def,step,pointer,name,&result["selectedOriginalValue"],st(output,"type")?,id,result_pin)?);
        }
    }
    if out.is_empty()||out.len()>64{return Err("E_RESOURCE: selected evidence extent".into());}
    Ok(out)
}
fn catalog(rows:&[Evidence],objective:&str)->Value {
    // Scope identity deliberately excludes semantic guesses. Different
    // contracts, operations, paths or scalar types are not a common field.
    let mut groups=BTreeMap::<&str,Vec<&Value>>::new();
    for e in rows { groups.entry(&e.family).or_default().push(&e.row); }
    let objective_terms=contract_source::tokens(objective);
    let mut ranked:Vec<_>=groups.into_iter().map(|(key, group)| {
        let first=group[0];
        let field_terms=contract_source::tokens(first["fieldName"].as_str().unwrap_or(""));
        let context_terms=contract_source::tokens(&format!("{} {}",first["operationId"].as_str().unwrap_or(""),first["originalPointer"].as_str().unwrap_or("")));
        let direct:BTreeSet<_>=objective_terms.intersection(&field_terms).cloned().collect();
        let context:BTreeSet<_>=objective_terms.intersection(&context_terms).cloned().collect();
        let explicit_field=!field_terms.is_empty()&&field_terms.is_subset(&objective_terms);
        let score=direct.len()*8+context.len()*2+usize::from(explicit_field)*16;
        let mut view=json!({"fieldFamilyDigest":key,"fieldName":first["fieldName"],
            "valueType":first["valueType"],"operationId":first["operationId"],
            "originalPointer":first["originalPointer"],"serviceOrigin":first["serviceOrigin"],
            "observations":group.len(),"rowDigests":group.iter().map(|r|&r["rowDigest"]).collect::<Vec<_>>(),
            "objectiveRelevance":{"matchedFieldTerms":direct,"matchedContextTerms":context,"explicitFieldName":explicit_field,
                "basis":"literal-source-field-and-operation-terms","semanticEquivalenceEstablished":false},
            "recommendedForReview":score>0});
        view["viewDigest"]=json!(sha(&view.to_string()));
        (score,view)
    }).collect();
    ranked.sort_by(|a,b|b.0.cmp(&a.0).then_with(||a.1["viewDigest"].as_str().cmp(&b.1["viewDigest"].as_str())));
    let views=ranked.into_iter().map(|(_,v)|v).collect::<Vec<_>>();
    json!(views)
}
// Feed the exact selected connector readings through the same general
// relational interpreter used by Office and other actual observation sources.
// Each field family is an isolated table so equal-looking names from unrelated
// contracts cannot silently become one measured quantity.
/// A selected original structured response is not a single scalar reading.
/// Compute within each separately reviewed original collection, retaining
/// exact item/field pointers and receipt lineage. No implicit concatenation
/// of pages, different requests, or time-separated observed datasets.
fn structured_relational_answers(objective:&str,original:&[&Value],view:&Value,memory:u64,c:&AtomicBool)->R<Vec<Value>>{
 use super::relational_observation::{collection_query,ratio_query,collect_scoped_json_facts,Source};
 let mut answers=Vec::new();let mut retained=0u64;let family=st(view,"fieldFamilyDigest")?;let name=st(view,"fieldName")?;
 for row in original{
    cancelled(c)?;let value=&row["value"];if !value.is_object()&&!value.is_array(){continue;}
    let pointer=row["originalPointer"].as_str().ok_or("E_EVIDENCE: exact structured selected field pointer")?;let original_row=st(row,"rowDigest")?;let receipt=st(row,"sourceReceiptDigest")?;
    let wrapper=format!("/{}",name.replace('~',"~0").replace('/',"~1"));let payload=json!({(name):value});let projection=sha(&payload.to_string());let root=format!("derived-selected-structured-reading:{original_row}");let scope=sha(&json!([original_row,receipt,pointer]).to_string());
    let current=memory.saturating_sub(retained);if current==0{return Err("E_RESOURCE: native structured connector report continuation".into())}
    let selected=json!([wrapper]);let mut facts=collect_scoped_json_facts(&payload,&root,&root,&projection,&scope,Some(&selected),current,Some(c))?;
    let mut lineage=BTreeMap::new();for fact in &mut facts{let path=fact.arguments.get(1).and_then(Value::as_str).ok_or("E_INTEGRITY: structured connector projection path")?;
       let relative=path.strip_prefix(&wrapper).filter(|tail|tail.is_empty()||tail.starts_with('/')).ok_or("E_INTEGRITY: structured connector projection escaped the original selected field")?;
       let original_pointer=format!("{pointer}{relative}");fact.sources=vec![receipt.to_owned()];lineage.insert(fact.id.clone(),json!({"actualOriginalSelectedReadingRowDigest":original_row,"actualOriginalServiceReceiptDigest":receipt,"actualOriginalResponseSha256":row["responseSha256"],"actualExactOriginalPointer":original_pointer,"actualOriginalTypedObservation":fact.arguments[2],"actualCollectionCountFromOriginalArray":fact.predicate.ends_with("collection_count"),"projectionNotIndependentNewSource":true,"externalTruthEstablished":false}));
    }
    let source=Source{root:root.clone(),id:root,sha:projection.clone(),capability:format!("selected original connector structured field {name}"),payload};
    let result=ratio_query(objective,&source,&facts).and_then(|r|if r.is_some(){Ok(r)}else{collection_query(objective,&source,&facts)});
    let(plan,text,mut witness)=match result{Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_INPUT:")=>continue,Err(e)=>return Err(e)};
    for w in &mut witness{w["originalEvidence"]=lineage.get(st(w,"factId")?).cloned().ok_or("E_INTEGRITY: native structured result lost exact original item witness")?;}
    let answer=json!({"fieldFamilyDigest":family,"fieldName":view["fieldName"],"state":"answered-from-selected-observations","answer":text,"sharedRelationalQuery":plan,"observationWitnesses":witness,"projectionSha256":projection,"actualOriginalSelectedReadingRowDigest":original_row,"calculationDomain":"within-one-exact-original-structured-field","actualCrossReceiptCollectionsMerged":false,"sourceTruthIndependentlyEstablished":false,"crossContextCausalMeaningEstablished":false});
    retained=retained.saturating_add((answer.to_string().len()as u64).saturating_mul(8));if retained>memory/2{return Err("E_RESOURCE: structured connector answer extent".into());}answers.push(answer);
 }Ok(answers)
}
fn relational_answers(objective:&str,rows:&[Evidence],views:&[Value],aliases:&BTreeMap<String,Value>,memory:u64,c:&AtomicBool)->R<Vec<Value>> {
    use super::relational_observation::{collection_query,EvidenceFact,Source};
    let mut answers=Vec::new();
    for view in views {
        cancelled(c)?;
        let family=st(view,"fieldFamilyDigest")?;
        let alias=aliases.get(family);
        let original:Vec<_>=rows.iter().filter(|r|r.family==family).map(|r|&r.row).collect();
        if alias.is_none()&&original.iter().any(|r|r["value"].is_object()||r["value"].is_array()){
            let derived=structured_relational_answers(objective,&original,view,memory,c)?;answers.extend(derived);continue;
        }
        if alias.is_none()&&!view["objectiveRelevance"]["matchedFieldTerms"].as_array().is_some_and(|v|!v.is_empty()) {continue;}
        // Preserve the acquired comparison-only role without inventing a new
        // operation. A mapped computational role must replay the original
        // intended calculation on fresh values using its logical port.
        if alias.is_some_and(|r|r["queryConstraint"].is_null()){continue;}
        let name=if let Some(role)=alias{st(role,"logicalFieldName")?}else{st(view,"fieldName")?};
        let data:Vec<_>=original.iter().map(|r|json!({(name):r["value"]})).collect();
        let payload=json!({"observations":data});
        let root=format!("derived-selected-original-readings:{family}");
        let projection=sha(&payload.to_string());
        let source=Source{root:root.clone(),id:root.clone(),sha:projection.clone(),capability:"selected original connector readings".into(),payload};
        let count_id=sha(&json!([family,"collection-count",original.iter().map(|r|&r["rowDigest"]).collect::<Vec<_>>()]).to_string());
        let mut facts=vec![EvidenceFact{id:count_id.clone(),predicate:"tool_observed_collection_count".into(),
            arguments:vec![json!(root),json!("/observations"),json!(original.len())],
            sources:original.iter().map(|r|r["sourceReceiptDigest"].as_str().unwrap_or("").to_owned()).collect()}];
        let mut lineage=BTreeMap::new();
        lineage.insert(count_id,json!({"kind":"selected-field-collection","selectedOriginalRows":original.iter().map(|r|json!({
            "rowDigest":r["rowDigest"],"sourceReceiptDigest":r["sourceReceiptDigest"],"originalPointer":r["originalPointer"]
        })).collect::<Vec<_>>() }));
        for (i,row) in original.iter().enumerate() {
            let path=format!("/observations/{i}/{}",name.replace('~',"~0").replace('/',"~1"));
            let id=st(row,"rowDigest")?.to_owned();
            facts.push(EvidenceFact{id:id.clone(),predicate:"tool_observed_field".into(),
                arguments:vec![json!(root),json!(path),row["value"].clone()],
                sources:vec![st(row,"sourceReceiptDigest")?.to_owned()]});
            lineage.insert(id,(**row).clone());
        }
        let (plan,text,mut witness)=match collection_query(objective,&source,&facts) {
            Ok(Some(v))=>v,
            Ok(None) if alias.is_none()=>continue,
            Err(e) if e.starts_with("E_INPUT:")&&alias.is_none()=>continue,
            Ok(None)=>return Err("E_EVIDENCE: fresh source could not realize the acquired objective operation".into()),
            Err(e)=>return Err(e),
        };
        if let Some(role)=alias {
            let actual=source_work_skill::query_constraint(&plan)?;let compatible=if role["freshObjectiveUsesCurrentFieldRole"]==true{source_work_skill::query_structure(&actual)==source_work_skill::query_structure(&role["queryConstraint"])}else{actual==role["queryConstraint"]};if !compatible{
                return Err("E_EVIDENCE: fresh calculation differs from the original acquired operation constraints".into());
            }
        }
        for w in &mut witness {
            w["originalEvidence"]=lineage.get(st(w,"factId")?).cloned().ok_or("E_INTEGRITY: relational result lost exact original witness")?;
        }
        let mut answer=json!({"fieldFamilyDigest":family,"fieldName":view["fieldName"],
            "state":"answered-from-selected-observations","answer":text,"sharedRelationalQuery":plan,
            "observationWitnesses":witness,"projectionSha256":projection,
            "calculationDomain":"only-the-owner-selected-typed-field-observations",
            "sourceTruthIndependentlyEstablished":false,"crossContextCausalMeaningEstablished":false});
        if alias.is_some(){answer["logicalRoleName"]=json!(name);}
        answers.push(answer);
    }
    Ok(answers)
}
fn knowledge(objective:&str,rows:&[Evidence],views:&[Value],aliases:&BTreeMap<String,Value>,memory:u64,c:&AtomicBool)->R<Value> {
    let mut comparisons=Vec::new();
    for v in views {
        let group:Vec<_>=rows.iter().filter(|r|r.family==v["fieldFamilyDigest"]).map(|r|&r.row).collect();
        if group.is_empty(){return Err("E_INTEGRITY: selected view is empty".into());}
        let distinct:BTreeSet<_>=group.iter().map(|r|r["value"].to_string()).collect();
        let same_uri=group.iter().map(|r|r["originalUri"].as_str()).collect::<BTreeSet<_>>().len()==1;
        let relation=if group.len()==1 {"one-observation"} else if distinct.len()==1 {"observed-values-equal"} else if same_uri {"same-request-observed-values-differ"} else {"different-request-observed-values-differ"};
        comparisons.push(json!({"fieldFamilyDigest":v["fieldFamilyDigest"],"fieldName":v["fieldName"],"valueType":v["valueType"],
            "relation":relation,"distinctValues":distinct.len(),"observations":group.len(),
            "sameConcreteUri":same_uri,"sourceRows":group.iter().map(|r|&r["rowDigest"]).collect::<Vec<_>>(),
            "externalTruthEstablished":false,"causalExplanationEstablished":false}));
    }
    Ok(json!({"schema":"asterion.control.selected-original-service-knowledge/1","observations":rows.iter().map(|r|&r.row).collect::<Vec<_>>(),
        "fieldComparisons":comparisons,"derivedAnswers":relational_answers(objective,rows,views,aliases,memory,c)?,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false,
        "retentionAuthorityGranted":false,"publicationAuthorized":false}))
}
fn manifest_document(objective:&str, knowledge:&Value)->R<(Value,String)> {
    let mut blocks=Vec::new();
    heading(&mut blocks,1,"Original service evidence");
    paragraph(&mut blocks,format!("Owner-selected reporting objective: {}",report_text(&json!(objective))));
    paragraph(&mut blocks,"Each value was reconstructed from a settled, explicitly reviewed original service response. This is a local evidence document, not a new fetch or an independent certification of source truth.");
    for v in knowledge["fieldComparisons"].as_array().ok_or("E_TYPE: comparison view")? {
        heading(&mut blocks,2,format!("{} · {}",st(v,"fieldName")?,st(v,"valueType")?));
        let relation=match v["relation"].as_str(){
            Some("one-observation")=>"One original observation.",
            Some("observed-values-equal")=>"The selected observed values are equal; source independence and truth are not established.",
            Some("same-request-observed-values-differ")=>"The same concrete request produced differing values in the selected original observations; no cause or correct value is established.",
            Some("different-request-observed-values-differ")=>"Different concrete requests produced differing values; this is not by itself a contradiction.",
            _=>return Err("E_TYPE: unknown source comparison".into())
        };
        paragraph(&mut blocks,relation);
        for mapping in knowledge["skillTransfer"]["freshRoleBindings"].as_array().into_iter().flatten().filter(|m|m["freshFieldFamilyDigest"]==v["fieldFamilyDigest"]){
            paragraph(&mut blocks,format!("Owner-selected logical role {} maps to original source field {}. This is a local computation binding, not an independent assertion of identical field semantics.",
                st(mapping,"logicalFieldName")?,st(mapping,"freshOriginalPointer")?));
        }
        for a in knowledge["derivedAnswers"].as_array().into_iter().flatten().filter(|a|a["fieldFamilyDigest"]==v["fieldFamilyDigest"]){
            paragraph(&mut blocks,format!("Calculated from selected observations: {}",st(a,"answer")?));
            paragraph(&mut blocks,"The arithmetic applies to the selected observed values only; their external meaning and comparability are not independently certified.");
        }
        let family=st(v,"fieldFamilyDigest")?;
        for r in knowledge["observations"].as_array().ok_or("E_TYPE: exact readings")?.iter().filter(|r|r["fieldFamilyDigest"]==family) {
            paragraph(&mut blocks,format!("Observed value: {}",report_text(&r["value"])));
            paragraph(&mut blocks,format!("Original service URI: {}",st(r,"originalUri")?));
            paragraph(&mut blocks,format!("Read step {} · operation {} · original field {}",r["readStep"].as_u64().unwrap_or(0)+1,st(r,"operationId")?,st(r,"originalPointer")?));
            paragraph(&mut blocks,format!("Response SHA-256: {} · receipt SHA-256: {}",st(r,"responseSha256")?,st(r,"sourceReceiptDigest")?));
            paragraph(&mut blocks,format!("Selected Work: {} · result SHA-256: {} · row SHA-256: {}",st(r,"workId")?,st(r,"workResultPin")?,st(r,"rowDigest")?));
        }
    }
    let doc=json!({"schema":"asterion.document/1","blocks":blocks});
    let mut plain=String::new();
    for b in &blocks {
        plain.push_str(st(b,"text")?); plain.push('\n');
    }
    Ok((doc,plain))
}
fn execution_basis(q:&Value)->R<String>{let mut basis=q.clone();let object=basis.as_object_mut().ok_or("E_TYPE: exact source execution request")?;object.remove("checkpoint");object.remove("grant");Ok(sha(&basis.to_string()))}
fn freeze_source_execution(q:&Value,objective:&str,know:&Value,skill:&Value,transfer:&Option<Value>,scope_digest:&str,selection:&Value)->R<Value>{let body=json!({"schema":"asterion.control.reviewed-source-execution-cursor/1","requestBasisDigest":execution_basis(q)?,"objective":objective,"knowledge":know,"sourceWorkSkill":skill,"sourceWorkSkillTransfer":transfer,"scopeDigest":scope_digest,"selectedViewDigests":selection,"actualCurrentSourceBindingsRetainedInWorkCursor":true,"externalEffectsAuthorized":false});Ok(json!({"state":"suspended","complete":false,"checkpoint":{"digest":sha(&body.to_string()),"body":body},"actualSourceGraphAndLocalOperationFrozen":true,"externalEffectsAuthorized":false,"publicationAuthorized":false}))}
pub(super) fn prepare(q:&Value,c:&AtomicBool)->R<Value> {
    cancelled(c)?;
    let objective=st(q,"objective")?;
    if q["externalEffectsAuthorized"]!=false||q["publicationAuthorized"]!=false {
        return Err("E_SCOPE: local document purpose only".into());
    }
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);if objective.len()as u64>memory/64{return Err("E_RESOURCE: original source document objective exceeds current physical grant".into());}
    if let Some(cursor)=q.get("checkpoint").filter(|v|!v.is_null()){let b=&cursor["body"];if q["resumableSourceWorkExecution"]!=true||b["schema"]!="asterion.control.reviewed-source-execution-cursor/1"||cursor["digest"]!=sha(&b.to_string())||b["requestBasisDigest"]!=execution_basis(q)?||b["objective"]!=objective||b["scopeDigest"]!=q["scopeDigest"]||b["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact current source execution cursor changed".into());}let transfer=if b["sourceWorkSkillTransfer"].is_null(){None}else{Some(b["sourceWorkSkillTransfer"].clone())};return finish_document(q,objective,&b["knowledge"],&b["sourceWorkSkill"],&transfer,st(b,"scopeDigest")?,&b["selectedViewDigests"],memory,c);}
    let extent=q.to_string().len() as u64;
    if extent.saturating_mul(16)>memory{return Err("E_RESOURCE: exact settled source extent".into());}
    let rows=evidence(q,c)?;
    let views=catalog(&rows,objective);
    let base_scope=json!({"objective":objective,"views":views,"settledResultPins":q["selectedRuns"].as_array().unwrap().iter().map(|r|json!({"workId":r["workId"],"resultPin":r["resultPin"]})).collect::<Vec<_>>()});
    let (selected,aliases,transfer,scope_digest,selection)=if let Some(skill)=q.get("sourceSkill") {
        if q["selectedViewDigests"].is_array(){return Err("E_SCOPE: skill mappings must bind acquired roles explicitly".into());}
        let fresh_views=views.as_array().unwrap().iter().map(|v|->R<Value>{
            let mut view=v.clone();
            let family=v["fieldFamilyDigest"].as_str().unwrap_or("");
            let group:Vec<_>=rows.iter().filter(|r|r.family==family).collect();
            view["distinctWorkResults"]=json!(group.iter().filter_map(|r|r.row["workId"].as_str()).collect::<BTreeSet<_>>().len());
            let receipt_digests=group.iter().filter_map(|r|r.row["sourceReceiptDigest"].as_str()).collect::<BTreeSet<_>>();
            view["distinctSourceReceipts"]=json!(receipt_digests.len());
            view["freshSourceReceiptDigests"]=json!(receipt_digests);if !skill["body"]["portableExecutionGraph"].is_null(){let raw=group.iter().map(|r|r.row.clone()).collect::<Vec<_>>();view["actualFreshDependencyGraphs"]=json!(source_work_skill::current_graphs(q,&raw,family,c)?);}
            Ok(view)
        }).collect::<R<Vec<_>>>()?;
        let offered=source_work_skill::review(skill,&fresh_views,objective,c)?;
        let scope=json!({"freshEvidence":base_scope,"sourceSkillDigest":skill["digest"],"roleChoices":offered,
            "historicalValuesReused":false,"networkAuthorityReused":false});
        let digest=sha(&scope.to_string());
        let Some(bindings)=q.get("selectedSkillBindings") else {
            return Ok(json!({"state":"review-source-work-skill-bindings","scope":scope,"scopeDigest":digest,
                "originalObservationsReplayed":true,"newNetworkReadExecuted":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
        };
        if q["scopeDigest"]!=digest{return Err("E_SCOPE: stale source-work skill binding scope".into());}
        let (selected,aliases,receipt)=source_work_skill::bind(skill,&offered,bindings,views.as_array().unwrap())?;
        let selection=json!(selected.iter().map(|v|&v["viewDigest"]).collect::<Vec<_>>());
        (selected,aliases,Some(receipt),digest,selection)
    }else{
        let digest=sha(&base_scope.to_string());
        let Some(selection)=q["selectedViewDigests"].as_array() else {
            return Ok(json!({"state":"review-original-service-report","scope":base_scope,"scopeDigest":digest,
                "originalObservationsReplayed":true,"newNetworkReadExecuted":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
        };
        if q["scopeDigest"]!=digest||selection.is_empty()||selection.len()>64{return Err("E_SCOPE: stale or empty selected evidence view".into());}
        let mut chosen=BTreeSet::new();
        let mut selected=Vec::new();
        for v in selection {
            let k=v.as_str().ok_or("E_TYPE: selected view digest")?;
            let view=views.as_array().unwrap().iter().find(|r|r["viewDigest"]==k).ok_or("E_SCOPE: unreviewed report view")?;
            if !chosen.insert(st(view,"fieldFamilyDigest")?.to_owned()) {return Err("E_SCOPE: duplicate selected evidence view".into());}
            selected.push(view.clone());
        }
        (selected,BTreeMap::new(),None,digest,json!(selection))
    };
    let chosen:BTreeSet<_>=selected.iter().filter_map(|v|v["fieldFamilyDigest"].as_str()).collect();
    let chosen_rows:Vec<_>=rows.into_iter().filter(|r|chosen.contains(r.family.as_str())).collect();
    let mut know=knowledge(objective,&chosen_rows,&selected,&aliases,memory,c)?;
    if let Some(t)=&transfer{know["skillTransfer"]=t.clone();}
    let skill=if let Some(prior)=q.get("sourceSkill"){if let Some(t)=&transfer{source_work_skill::evolved(q,prior,&selected,&know,t,c)?}else{prior.clone()}}else{source_work_skill::acquire(q,&selected,&know,c)?};
    // Host revalidates the original report Work by replaying the source intent
    // and skill derivation rather than regenerating its binary document.
    if q["replayAcquiredSkillOnly"]==true {
        return Ok(json!({"state":"reconstructed-source-work-skill","scopeDigest":scope_digest,"sourceWorkSkill":skill,
            "knowledge":know,"originalObservationsReplayed":true,"newNetworkReadExecuted":false,
            "externalEffectsAuthorized":false,"publicationAuthorized":false}));
    }
    if q["resumableSourceWorkExecution"]==true{return freeze_source_execution(q,objective,&know,&skill,&transfer,&scope_digest,&selection);}
    finish_document(q,objective,&know,&skill,&transfer,&scope_digest,&selection,memory,c)
}
fn finish_document(q:&Value,objective:&str,know:&Value,skill:&Value,transfer:&Option<Value>,scope_digest:&str,selection:&Value,memory:u64,c:&AtomicBool)->R<Value>{
    cancelled(c)?;
    let (doc,plain)=manifest_document(objective,know)?;
    let mut budget=asterion_store::owned_inference::Budget::new(memory,q["grant"]["work"].as_u64().unwrap_or(50_000_000).min(200_000_000));
    let codec=json!({"schema":"asterion.codec/1","format":"docx","input":"document","maximumTextBytes":1<<20,"maximumParagraphs":4096,"maximumOutputBytes":4<<20});
    let encoded=asterion_store::owned_codec::encode(&codec,&json!({"document":doc}),&mut budget,c).map_err(|e|e.to_string())?;
    let bytes=encoded["bytes"]["nativeBytes"].as_array().ok_or("E_TYPE: editable document output")?;
    let decode=json!({"schema":"asterion.codec/1","format":"text-original","maximumDocumentXmlBytes":4<<20});
    let checked=asterion_store::owned_codec::decode(&decode,&json!({"bytes":{"nativeBytes":bytes},"sourceMime":"application/vnd.openxmlformats-officedocument.wordprocessingml.document"}),&mut budget,c).map_err(|e|e.to_string())?;
    if checked["sourceSha256"]!=encoded["sha256"] {return Err("E_INTEGRITY: editable document readback identity".into());}
    let projected=st(&checked,"text")?;
    // The existing conventional decoder reads structural paragraphs; compare
    // the complete paragraph sequence, not merely a successful archive parse.
    if projected.trim_end_matches('\n')!=plain.trim_end_matches('\n') {
        return Err("E_INTEGRITY: encoded editable document does not reproduce selected source text".into());
    }
    let graph_receipt=if skill["body"]["portableExecutionGraph"].is_null(){Value::Null}else{let proofs=transfer.as_ref().map(|t|t["freshRoleBindings"].as_array().into_iter().flatten().map(|r|r["actualFreshExecutionGraphProof"].clone()).collect::<Vec<_>>()).unwrap_or_default();let actual_queries=know["derivedAnswers"].as_array().into_iter().flatten().map(|r|json!({"fieldFamilyDigest":r["fieldFamilyDigest"],"actualNativeQueryDigest":sha(&r["sharedRelationalQuery"].to_string()),"actualOriginalEvidenceWitnessDigest":sha(&r["observationWitnesses"].to_string()),"actualNativeAnswerDerived":r["state"]=="answered-from-selected-observations"})).collect::<Vec<_>>();json!({"schema":"asterion.control.reviewed-source-execution-graph-replay/1","portableGraphDigest":skill["body"]["portableExecutionGraph"]["digest"],"actualReplayOriginGraphDigest":q["sourceSkill"]["body"]["portableExecutionGraph"]["digest"],"actualFreshRoleDependencyProofs":proofs,"actualAllMappedRoleDependencyGraphsReproduced":!proofs.is_empty()&&proofs.iter().all(|p|p["actualPreviouslyIndependentlyQualifiedGraphReproduced"]==true),"actualLocalOperationReceipts":actual_queries,"actualEditableDocumentReadbackDigest":encoded["sha256"],"actualReadbackVerified":true,"historicalValuesReused":false,"actualExternalWorldTruthEstablished":false,"automaticActivationAuthorized":false,"externalEffectsAuthorized":false})};
    let knowledge_source=serde_json::to_string_pretty(&know).map_err(|e|e.to_string())?;
    let skill_source=serde_json::to_string_pretty(&skill).map_err(|e|e.to_string())?;
    Ok(json!({"schema":"asterion.control.source-evidence-document/1","state":"native-document-created","scopeDigest":scope_digest,
        "selectedViewDigests":selection,"document":doc,"knowledge":know,"sourceWorkSkill":skill,"sourceWorkSkillTransfer":transfer,"actualPortableExecutionGraphReplay":graph_receipt,
        "generatedArtifacts":[{"filename":"original-service-evidence.docx","mime":encoded["mime"],"sha256":encoded["sha256"],"bytes":bytes},
          {"filename":"original-service-knowledge.json","mime":"application/json","sha256":sha(&knowledge_source),"source":knowledge_source},
          {"filename":"source-work-skill.json","mime":"application/json","sha256":sha(&skill_source),"source":skill_source}],
        "actualConventionalDocumentEncoded":true,"editableDocumentTextReadbackVerified":true,"originalObservationsReplayed":true,
        "newNetworkReadExecuted":false,"knowledgeRetentionAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
