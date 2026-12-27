//! Learn an inert, portable intent/typed-source workflow schema from completed
//! evidence work. A transferable role is not a permission, endpoint, remembered
//! result, or assertion that a new service uses identical field semantics.
#[path="source_work_graph.rs"]mod graph;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use super::contract_source;
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: source-work skill {k}"))}
fn cancelled(c:&AtomicBool)->R<()> { if c.load(Ordering::Acquire){Err("E_CANCELLED: source-work skill".into())}else{Ok(())} }
fn typed(s:&str)->bool{matches!(s,"string"|"boolean"|"number"|"integer")}

/// Retain the derived query's intent, never its results, observed row counts,
/// values, identities, or execution receipts. Filter criteria are bound by
/// the digest of the parsed original-objective constraint, not its scalar.
pub(super) fn query_constraint(plan:&Value)->R<Value>{
    let op=st(plan,"operation")?;
    if !matches!(op,"mean"|"sum"|"count"|"min"|"max"){return Err("E_TYPE: unsupported shared relational intent".into());}
    let mut filters=Vec::new();
    for filter in plan["filters"].as_array().ok_or("E_TYPE: source-work filters")? {
        // Preserve the parsed criterion identity without carrying a scalar
        // from the historical source into the portable skill body.
        filters.push(json!({"field":filter["field"],"operator":filter["operator"],
            "objectiveCriterionDigest":sha(&filter["comparisonValue"].to_string())}));
    }
    Ok(json!({"operation":op,"measure":plan["measure"],"groupBy":plan["groupBy"],"filters":filters}))
}

/// Extract the real dependency closure by following typed prior-result ports.
/// Output role schema can transfer to a different operation graph; the original
/// graph establishes how the skill was acquired, not a demanded API layout.
fn dependency_pattern(def:&Value,target:usize,c:&AtomicBool)->R<Value>{
    let steps=def["steps"].as_array().filter(|a|!a.is_empty()&&a.len()<=8).ok_or("E_TYPE: original source dependency graph")?;
    if target>=steps.len(){return Err("E_INTEGRITY: original selected output step".into());}
    let mut needed=BTreeSet::new();
    let mut stack=vec![target];
    while let Some(i)=stack.pop(){
        cancelled(c)?;
        if !needed.insert(i){continue;}
        let ports=steps[i]["parameters"].as_object().ok_or("E_TYPE: original source input ports")?;
        for p in ports.values(){
            if p["source"]=="response"{
                let prior=p["step"].as_u64().ok_or("E_TYPE: original response producer")? as usize;
                if prior>=i{return Err("E_INTEGRITY: source dependency ordering".into());}
                stack.push(prior);
            }else if p["source"]!="publicInput"{return Err("E_SCOPE: unsupported source input authority".into());}
        }
    }
    let ordered:Vec<_>=needed.into_iter().collect();
    let positions:BTreeMap<_,_>=ordered.iter().enumerate().map(|(i,k)|(*k,i)).collect();
    let mut nodes=Vec::new();
    for ix in &ordered {
        let step=&steps[*ix];let mut inputs=Vec::new();
        for (port,b) in step["parameters"].as_object().unwrap(){
            let typ=st(b,"type")?;
            if !typed(typ){return Err("E_TYPE: original source port type".into());}
            let input=if b["source"]=="publicInput" {
                json!({"portRole":port,"type":typ,"binding":"fresh-reviewed-public-input","inputRole":st(b,"key")?})
            }else{
                let prior=b["step"].as_u64().ok_or("E_TYPE: original response producer")? as usize;
                let origin=positions.get(&prior).ok_or("E_INTEGRITY: original dependency missing")?;
                json!({"portRole":port,"type":typ,"binding":"read-response-field","producerRole":origin,"producerFieldRole":st(b,"pointer")?})
            };
            inputs.push(input);
        }
        nodes.push(json!({"nodeRole":positions[ix],"operationIntentTerms":contract_source::tokens(st(step,"operationId")?),
            "inputs":inputs,"effectClass":"separately-reviewed-public-observation"}));
    }
    Ok(json!({"dependencyRoles":nodes,"outputRole":positions[&target],"reusesObservedValues":false,"networkAuthorityRetained":false}))
}

/// Derive from already reconstructed exact selected knowledge; the originating
/// report codec and shared interpreter are verified by the calling Work route.
pub(super) fn acquire(q:&Value,selected:&[Value],knowledge:&Value,c:&AtomicBool)->R<Value>{
    let objective=st(q,"objective")?;
    let runs=q["selectedRuns"].as_array().ok_or("E_TYPE: original source runs")?;
    let observations=knowledge["observations"].as_array().ok_or("E_TYPE: original source knowledge")?;
    if selected.is_empty()||selected.len()>64{return Err("E_RESOURCE: source-work skill roles".into());}
    let mut slots=Vec::new();
    let mut acquisition=Vec::new();let mut graph_roles=Vec::new();
    for (i,view) in selected.iter().enumerate(){
        cancelled(c)?;
        let family=st(view,"fieldFamilyDigest")?;
        let name=st(view,"fieldName")?;
        let typ=st(view,"valueType")?;
        if !typed(typ){return Err("E_TYPE: selected scalar field type".into());}
        let rows:Vec<_>=observations.iter().filter(|r|r["fieldFamilyDigest"]==family).collect();
        if rows.is_empty(){return Err("E_INTEGRITY: selected role has no original proof".into());}
        let distinct_work=rows.iter().filter_map(|r|r["workId"].as_str()).collect::<BTreeSet<_>>().len();
        let distinct_sources=rows.iter().filter_map(|r|r["sourceReceiptDigest"].as_str()).collect::<BTreeSet<_>>().len();
        // Preserve the distinction between one observation and a comparison,
        // not an arbitrary historical sample count.
        let min=if distinct_work>=2&&distinct_sources>=2{2}else{1};
        let answer=knowledge["derivedAnswers"].as_array().into_iter().flatten().find(|r|r["fieldFamilyDigest"]==family);
        let intent=answer.map(|a|query_constraint(&a["sharedRelationalQuery"])).transpose()?.unwrap_or(Value::Null);
        let mut patterns=BTreeMap::new();
        for row in &rows {
            let run=runs.iter().find(|r|r["workId"]==row["workId"]).ok_or("E_INTEGRITY: original source Work missing")?;
            let def=&run["expectedNativeResult"]["sourceBoundReadDefinition"];
            let step=row["readStep"].as_u64().ok_or("E_TYPE: selected output read")? as usize;
            let pattern=dependency_pattern(def,step,c)?;
            patterns.insert(sha(&pattern.to_string()),pattern);
        }
        let role=format!("field-role-{}",i+1);
        slots.push(json!({"roleId":role,"logicalFieldName":name,"intentTerms":contract_source::tokens(name),
            "valueType":typ,"minimumDistinctWorkAndReceiptObservations":min,"sameFieldFamilyWithinRole":true,
            "originalObjectiveQueryConstraint":intent,"originalDependencySchemas":patterns.into_values().collect::<Vec<_>>(),
            "bindingRequiresFreshReview":true}));
        graph_roles.push(json!({"roleId":role,"originalFieldFamilyDigest":family,"valueType":typ,"originalObjectiveQueryConstraint":intent}));
        acquisition.push(json!({"roleId":role,"originalFieldFamilyDigest":family,
            "sourceResultPins":rows.iter().filter_map(|r|r["workResultPin"].as_str()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>(),
            "originalReceiptDigests":rows.iter().filter_map(|r|r["sourceReceiptDigest"].as_str()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>()}));
    }
    let mut body=json!({"schema":"asterion.control.source-work-skill/1","originalObjective":objective,
        "roles":slots,"intentEngine":"shared-original-observation-relational-inference",
        "sourceContractSchemaIsTransferable":true,"observedValuesRetained":false,
        "networkAuthorityRetained":false,"publicationAuthorityRetained":false,"ownerBindingRequired":true,
        "acquiredRoleProvenance":acquisition});
    if q["legacySourceWorkSkillReplay"]!=true{let graph=graph::frozen(q,&graph_roles,observations,c)?;body["originalSourceContentPins"]=json!(graph["body"]["originalDependencyResponseContentPins"].as_array().into_iter().flatten().chain(graph["body"]["originalDependencyReceiptPins"].as_array().into_iter().flatten()).filter_map(Value::as_str).collect::<BTreeSet<_>>());body["portableExecutionGraph"]=graph;}
    Ok(json!({"body":body,"digest":sha(&body.to_string())}))
}

fn roles(skill:&Value)->R<&Vec<Value>> {
    let b=&skill["body"];
    if b["schema"]!="asterion.control.source-work-skill/1"||skill["digest"]!=sha(&b.to_string())||
        b["intentEngine"]!="shared-original-observation-relational-inference"||b["observedValuesRetained"]!=false||
        b["networkAuthorityRetained"]!=false||b["publicationAuthorityRetained"]!=false||b["ownerBindingRequired"]!=true
        ||st(b,"originalObjective")?.len()>1024{
        return Err("E_INTEGRITY: inert acquired source-work skill identity".into());
    }
    let rs=b["roles"].as_array().filter(|r|!r.is_empty()&&r.len()<=64).ok_or("E_TYPE: skill roles")?;
    let mut ids=BTreeSet::new();
    for r in rs{
        if !ids.insert(st(r,"roleId")?)||!typed(st(r,"valueType")?)||
            !matches!(r["minimumDistinctWorkAndReceiptObservations"].as_u64(),Some(1|2))||
            r["sameFieldFamilyWithinRole"]!=true||r["bindingRequiresFreshReview"]!=true||
            st(r,"logicalFieldName")?.len()>96{
            return Err("E_SCOPE: invalid transferable role shape".into());
        }
    }
    Ok(rs)
}
pub(super) fn review(skill:&Value,views:&[Value],objective:&str,c:&AtomicBool)->R<Value>{
    let rs=roles(skill)?;
    let changed=skill["body"]["originalObjective"]!=objective;let portable=&skill["body"]["portableExecutionGraph"];if changed&&portable.is_null(){return Err("E_SCOPE: legacy skill has no transferable execution graph".into());}
    let historical:BTreeSet<_>=skill["body"]["acquiredRoleProvenance"].as_array().into_iter().flatten()
        .flat_map(|p|p["originalReceiptDigests"].as_array().into_iter().flatten()).filter_map(Value::as_str).collect();
    let mut options=Vec::new();
    for r in rs {
        cancelled(c)?;
        let alias=st(r,"logicalFieldName")?;
        let terms=contract_source::tokens(alias);
        let floor=r["minimumDistinctWorkAndReceiptObservations"].as_u64().unwrap();
        let mut candidates=Vec::new();
        for v in views {
            if v["valueType"]!=r["valueType"]||
               v["distinctWorkResults"].as_u64().unwrap_or(0)<floor||
               v["distinctSourceReceipts"].as_u64().unwrap_or(0)<floor||
               !v["freshSourceReceiptDigests"].as_array().is_some_and(|ds|ds.iter().all(|d|d.as_str().is_some_and(|p|!historical.contains(p)))){continue;}
            let key=st(v,"fieldName")?;
            let fresh_terms=contract_source::tokens(key);
            let common=terms.intersection(&fresh_terms).count();
            let identical=terms==fresh_terms;
            let graph_proof=if portable.is_null(){Value::Null}else{graph::fresh(portable,st(r,"roleId")?,v["actualFreshDependencyGraphs"].as_array().map(Vec::as_slice).unwrap_or(&[]))?};if !portable.is_null()&&graph_proof["allCurrentOriginalDependencyObservationsDisjointFromHistorical"]!=true{continue;}
            let mut candidate=json!({"viewDigest":v["viewDigest"],"fieldName":key,"valueType":v["valueType"],
                "serviceOrigin":v["serviceOrigin"],"originalPointer":v["originalPointer"],"fieldFamilyDigest":v["fieldFamilyDigest"],
                "observations":v["observations"],"literalIntentOverlap":common,
                "sameLiteralRoleName":identical,"semanticEquivalenceEstablished":false,"ownerBindingRequired":true});
            if !portable.is_null(){candidate["actualFreshExecutionGraphProof"]=graph_proof.clone();candidate["freshObjectiveUsesCurrentFieldRole"]=json!(changed);}
            candidates.push((common+usize::from(identical)*16+usize::from(graph_proof["actualPreviouslyIndependentlyQualifiedGraphReproduced"]==true)*32,candidate));
        }
        candidates.sort_by(|a,b|b.0.cmp(&a.0).then_with(||a.1["viewDigest"].as_str().cmp(&b.1["viewDigest"].as_str())));
        options.push(json!({"roleId":r["roleId"],"logicalFieldName":alias,"valueType":r["valueType"],
            "requiredDistinctObservations":floor,"queryConstraint":r["originalObjectiveQueryConstraint"],
            "compatibleFreshViews":candidates.into_iter().map(|(_,v)|v).collect::<Vec<_>>() }));
    }
    Ok(json!(options))
}

/// Bind every acquired role once, to a different current typed field family.
/// Aliases are local computation ports only, never modifications to source.
pub(super) fn bind(skill:&Value,offered:&Value,bindings:&Value,views:&[Value])->R<(Vec<Value>,BTreeMap<String,Value>,Value)>{
    let rs=roles(skill)?;
    let choices=offered.as_array().ok_or("E_TYPE: fresh role choices")?;
    let bindings=bindings.as_array().filter(|b|b.len()==rs.len()).ok_or("E_SCOPE: each skill role requires explicit fresh mapping")?;
    let mut used_roles=BTreeSet::new();let mut used_views=BTreeSet::new();
    let mut selected=Vec::new();let mut aliases=BTreeMap::new();let mut records=Vec::new();
    for b in bindings {
        if b.as_object().map_or(0,|m|m.len())!=2{return Err("E_SCOPE: role mapping contains extra authority".into());}
        let id=st(b,"roleId")?;let digest=st(b,"viewDigest")?;
        if !used_roles.insert(id)||!used_views.insert(digest){return Err("E_SCOPE: duplicate role or source field mapping".into());}
        let r=rs.iter().find(|v|v["roleId"]==id).ok_or("E_SCOPE: unknown acquired role")?;
        let choice=choices.iter().find(|v|v["roleId"]==id).ok_or("E_SCOPE: absent reviewed role mapping")?;
        let candidate=choice["compatibleFreshViews"].as_array().into_iter().flatten().find(|a|a["viewDigest"]==digest).ok_or("E_SCOPE: mismatched typed field or insufficient fresh original observations")?;
        let v=views.iter().find(|v|v["viewDigest"]==digest).ok_or("E_SCOPE: selected fresh view changed")?;
        let family=st(v,"fieldFamilyDigest")?;
        let changed=candidate["freshObjectiveUsesCurrentFieldRole"]==true;let mut alias=json!({"roleId":id,"logicalFieldName":if changed{v["fieldName"].clone()}else{r["logicalFieldName"].clone()},"queryConstraint":r["originalObjectiveQueryConstraint"]});if changed{alias["freshObjectiveUsesCurrentFieldRole"]=json!(true);}aliases.insert(family.to_owned(),alias);
        selected.push(v.clone());
        let mut record=json!({"roleId":id,"logicalFieldName":r["logicalFieldName"],
            "freshOriginalField":v["fieldName"],"freshFieldFamilyDigest":family,"freshViewDigest":digest,
            "freshOriginalPointer":v["originalPointer"],"freshServiceOrigin":v["serviceOrigin"],
            "ownerSelectedSemanticMapping":true,"semanticEquivalenceIndependentlyEstablished":false});if candidate.get("actualFreshExecutionGraphProof").is_some(){record["actualFreshExecutionGraphProof"]=candidate["actualFreshExecutionGraphProof"].clone();record["freshObjectiveUsesCurrentFieldRole"]=json!(changed);}records.push(record);
    }
    let receipt=json!({"schema":"asterion.control.source-work-skill-transfer/1","skillDigest":skill["digest"],
        "freshRoleBindings":records,"historicalObservedValuesReused":false,"networkAuthorityReused":false,
        "sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false});
    Ok((selected,aliases,receipt))
}

pub(super) fn current_graphs(q:&Value,rows:&[Value],family:&str,c:&AtomicBool)->R<Vec<Value>>{graph::actual_graphs(q,rows,family,c)}
pub(super) fn query_structure(plan:&Value)->Value{json!({"operation":plan["operation"],"measureSpecified":!plan["measure"].is_null(),"groupBySpecified":!plan["groupBy"].is_null(),"filterOperators":plan["filters"].as_array().into_iter().flatten().map(|f|f["operator"].clone()).collect::<Vec<_>>()})}

/// Retain a genuinely new observed reusable dependency mechanism only when
/// every mapped role has actual independently repeated destination closure.
/// Identical procedures continue to reuse the previously qualified capsule;
/// the new result still carries its separate current execution receipt.
pub(super) fn evolved(q:&Value,prior:&Value,selected:&[Value],knowledge:&Value,transfer:&Value,c:&AtomicBool)->R<Value>{
 let portable=&prior["body"]["portableExecutionGraph"];if portable.is_null(){return Ok(prior.clone());}let bindings=transfer["freshRoleBindings"].as_array().ok_or("E_INTEGRITY: exact mapped execution graph roles")?;
 let mut new_topology=false;for row in bindings{let proof=&row["actualFreshExecutionGraphProof"];if proof["allCurrentOriginalDependencyObservationsDisjointFromHistorical"]!=true{return Ok(prior.clone());}let actual=proof["actualFreshDependencyCoverage"].as_array().ok_or("E_INTEGRITY: destination dependency qualification")?;
 if !actual.iter().any(|r|r["sourceDisjointGraphReproductionEstablished"]==true){return Ok(prior.clone());}let stage=portable["body"]["stages"].as_array().into_iter().flatten().find(|r|r["roleId"]==row["roleId"]).ok_or("E_SCOPE: original graph stage unavailable")?;
 for a in actual.iter().filter(|r|r["sourceDisjointGraphReproductionEstablished"]==true){if !stage["freshSourcePrerequisiteAlternatives"].as_array().is_some_and(|s|s.iter().any(|old|old["typedDependencyGraphDigest"]==a["typedDependencyGraphDigest"]&&old["sourceDisjointGraphReproductionEstablished"]==true)){new_topology=true;}}
 }
 if !new_topology{return Ok(prior.clone());}
 let mut next=acquire(q,selected,knowledge,c)?;let mut body=next["body"].clone();
 // Earlier source/input lineage stays excluded after evolution without
 // copying old observations into the new procedure.
 let mut graph=body["portableExecutionGraph"]["body"].clone();for key in ["originalWorkResultPins","originalDependencyReceiptPins","originalDependencyResponseContentPins"]{let all=graph[key].as_array().into_iter().flatten().chain(portable["body"][key].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();graph[key]=json!(all);}body["originalSourceContentPins"]=json!(graph["originalDependencyResponseContentPins"].as_array().into_iter().flatten().chain(graph["originalDependencyReceiptPins"].as_array().into_iter().flatten()).filter_map(Value::as_str).collect::<BTreeSet<_>>());body["portableExecutionGraph"]=json!({"digest":sha(&graph.to_string()),"body":graph});
 body["oneRecoverablePredecessorWorkflowDigest"]=prior["digest"].clone();body["actualSourceDisjointWorkflowMechanismEvolution"]=json!({"actualPreviousPortableGraphDigest":portable["digest"],"actualFreshBindingProofDigest":sha(&transfer.to_string()),"actualDestinationGraphIndependentlyRepeated":true,"actualOriginalLocalOperationContractPreserved":true,"previousSourceScopesRemainDistinct":true,"globalReplacementEstablished":false,"existingOwnerReviewRequired":true,"automaticActivationAuthorized":false});
 next["digest"]=json!(sha(&body.to_string()));next["body"]=body;Ok(next)
}
