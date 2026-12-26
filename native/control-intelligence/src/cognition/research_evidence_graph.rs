//! General evidence reconciliation and causal knowledge graph. Original
//! records remain claims with exact provenance. Cross-source identity,
//! observation regimes and directed relationships are not silently equated.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: research evidence graph {k}"))}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn words(s:&str)->BTreeSet<String>{let mut a=String::new();let mut lower=false;for c in s.chars(){if lower&&c.is_uppercase(){a.push(' ');}a.push(if c.is_alphanumeric(){c.to_lowercase().next().unwrap_or(c)}else{' '});lower=c.is_lowercase();}a.split_whitespace().filter(|w|w.len()>1).map(str::to_owned).collect()}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: original evidence reconciliation".into())}else{Ok(())}}
fn scalar(v:&Value)->bool{v.is_string()||v.is_number()||v.is_boolean()}
fn kind(v:&Value)->&'static str{if v.is_string(){"string"}else if v.is_boolean(){"boolean"}else if v.is_number(){"number"}else{"other"}}
fn identifier(k:&str)->usize{let w=words(k);if w.contains("id")||w.contains("identifier")||w.contains("key"){100}else if w.contains("name")||w.contains("label")||w.contains("code"){35}else{0}}
fn temporal(k:&str)->bool{words(k).iter().any(|w|matches!(w.as_str(),"time"|"timestamp"|"date"|"epoch"|"version"|"revision"|"period"))}
#[derive(Clone)]
struct Table{source:Value,path:String,rows:Vec<Value>,fields:BTreeMap<String,String>,pin:String}
fn ref_table(t:&Table)->Value{json!({"sourceId":t.source["sourceId"],"sourceKind":t.source["sourceKind"],"sourceSha256":t.source["sourceSha256"],
    "sourceScopeDigest":t.source["sourceScopeDigest"],"collectionPointer":t.path,"tableDigest":t.pin,"rowCount":t.rows.len()})}
fn witness(t:&Table,i:usize,p:&str,v:&Value)->Value{json!({"sourceId":t.source["sourceId"],"sourceKind":t.source["sourceKind"],
    "sourceScopeDigest":t.source["sourceScopeDigest"],"sourceSha256":t.source["sourceSha256"],"originalPointer":format!("{}/{i}/{}",t.path,esc(p)),
    "valueSha256":sha(&v.to_string()),"providerReportedOnly":t.source["providerReportedOnly"]==true,"independentTruthEstablished":false})}
fn tables(v:&Value,path:&str,source:&Value,out:&mut Vec<Table>,depth:u8,c:&AtomicBool)->R<()>{
    stop(c)?;if depth>10||out.len()>64{return Err("E_RESOURCE: original evidence graph tables".into());}
    if let Some(a)=v.as_array(){
        if (1..=512).contains(&a.len())&&a.iter().all(Value::is_object){
            let mut fields=BTreeMap::new();
            for(k,x)in a[0].as_object().unwrap(){
                if scalar(x)&&a.iter().all(|r|r.get(k).is_some_and(|x2|scalar(x2)&&kind(x2)==kind(x))){fields.insert(k.clone(),kind(x).into());}
            }
            if fields.len()>=2&&fields.len()<=48{
                let pin=sha(&json!([source["sourceId"],source["sourceSha256"],source["sourceScopeDigest"],path,&fields]).to_string());
                out.push(Table{source:source.clone(),path:path.into(),rows:a.clone(),fields,pin});
            }
            for(i,r)in a.iter().enumerate().take(32){for(k,v)in r.as_object().unwrap(){if v.is_array()||v.is_object(){tables(v,&format!("{path}/{i}/{}",esc(k)),source,out,depth+1,c)?;}}}
        }
    }else if let Some(m)=v.as_object(){
        for(k,v)in m{if v.is_array()||v.is_object(){tables(v,&format!("{path}/{}",esc(k)),source,out,depth+1,c)?;}}
    }
    Ok(())
}
fn input(q:&Value,c:&AtomicBool)->R<Vec<Table>>{
    let mut out=Vec::new();let mut ids=BTreeSet::new();
    for row in q["sourceObservations"].as_array().into_iter().flatten(){
        let id=st(row,"sourceId")?;let raw=st(row,"sourceJson")?;let scope=st(row,"sourceScopeDigest")?;
        if !ids.insert(id)||scope.len()!=64||sha(raw)!=st(row,"sourceSha256")?||raw.len()>512*1024||
            row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: exact separately selected original graph sources".into());}
        let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original structured evidence graph source")?;
        if doc["openapi"].is_string(){continue;}
        // Do not retain duplicate copies of source bodies in each table.
        let source=json!({"sourceId":id,"sourceKind":row["sourceKind"],"sourceScopeDigest":scope,"sourceSha256":row["sourceSha256"],
            "providerReportedOnly":row["providerReportedOnly"]==true||row["sourceKind"]=="reviewed-partner-outcome-observation"});
        if let Some(p)=row.get("selectedPointers"){
            for path in p.as_array().ok_or("E_SCOPE: original graph selected fields")?{
                let p=path.as_str().ok_or("E_TYPE: original graph source pointer")?;
                tables(doc.pointer(p).ok_or("E_SCOPE: original graph field missing")?,p,&source,&mut out,0,c)?;
            }
        }else{tables(&doc,"",&source,&mut out,0,c)?;}
    }
    Ok(out)
}
fn index(t:&Table,k:&str)->BTreeMap<String,Vec<usize>>{
    let mut out:BTreeMap<String,Vec<usize>>=BTreeMap::new();
    for(i,r)in t.rows.iter().enumerate(){if let Some(v)=r.get(k){out.entry(v.to_string()).or_default().push(i);}}
    out
}
fn choices(t:&[Table],c:&AtomicBool)->R<Vec<Value>>{
    let mut result=Vec::new();
    for (i,a) in t.iter().enumerate(){
        for b in &t[i+1..]{
            stop(c)?;
            if a.source["sourceId"]==b.source["sourceId"]||a.source["sourceSha256"]==b.source["sourceSha256"]{continue;}
            for (ak,at) in &a.fields{
                for(bk,bt)in &b.fields{
                    if at!=bt||at=="boolean"{continue;}
                    // Identifiers may differ in name, but a common literal
                    // value alone does not establish semantic identity.
                    let role=identifier(ak).min(identifier(bk));
                    if role==0&&canon(ak)!=canon(bk){continue;}
                    if role==0&&(temporal(ak)||temporal(bk)||at=="number"){continue;}
                    let ai=index(a,ak);let bi=index(b,bk);
                    let shared=ai.keys().filter(|k|bi.contains_key(*k)).count();
                    if shared==0||shared*2<ai.len().min(bi.len()){continue;}
                    let unique=ai.values().all(|v|v.len()==1)&&bi.values().all(|v|v.len()==1);
                    let labels=if canon(ak)==canon(bk){100}else{10*words(ak).intersection(&words(bk)).count()};
                    let mut common=Vec::new();let mut regimes=Vec::new();
                    for (x,xt) in &a.fields{if x==ak{continue;}
                        for(y,yt)in &b.fields{if y==bk||xt!=yt||canon(x)!=canon(y){continue;}
                            if temporal(x)&&temporal(y){regimes.push(json!({"left":x,"right":y,"kind":"temporal-or-revision-context"}));}
                            else{common.push(json!({"left":x,"right":y,"role":canon(x),"kind":xt}));}
                        }
                    }
                    // More than one source may describe a different time,
                    // instrument, or world state. Exact regime bindings are
                    // separately accepted and never guessed to be equal.
                    if common.is_empty(){continue;}
                    let rank=role+labels+if unique{25}else{0}+shared.min(32);
                    let mut row=json!({"leftTable":ref_table(a),"rightTable":ref_table(b),"leftIdentityField":ak,"rightIdentityField":bk,
                        "sharedIdentityValueCount":shared,"uniqueIdentityInBoth":unique,"roleScore":rank,"propertyCorrespondences":common,
                        "possibleRegimeFields":regimes,"semanticIdentityNotEstablished":true,"requiresExplicitCorrespondenceReview":true});
                    row["joinDigest"]=json!(sha(&row.to_string()));result.push(row);
                    if result.len()>512{return Err("E_RESOURCE: narrow original evidence graph correspondence scope".into());}
                }
            }
        }
    }
    result.sort_by(|a,b|b["roleScore"].as_u64().cmp(&a["roleScore"].as_u64()).then_with(||a["joinDigest"].as_str().cmp(&b["joinDigest"].as_str())));
    result.truncate(128);Ok(result)
}
fn logical_relations(t:&[Table],c:&AtomicBool)->R<Vec<Value>>{
    let mut out=Vec::new();
    for table in t{
        stop(c)?;
        // Recognize a structural relation record, not a list of domain
        // predicates. These are attributed edges, never causal discoveries.
        let fields=&table.fields;
        let endpoint=|roles:&[&str]|{
            let v=fields.keys().filter(|k|roles.contains(&canon(k).as_str())).cloned().collect::<Vec<_>>();
            if v.len()==1{Some(v[0].clone())}else{None}
        };
        let Some(from)=endpoint(&["from","source","subject","fromid","sourceid","subjectid"])else{continue;};
        let Some(to)=endpoint(&["to","target","object","toid","targetid","objectid"])else{continue;};
        let Some(rel)=endpoint(&["relation","predicate","edgetype","relationship"])else{continue;};
        if fields.get(&rel).map(String::as_str)!=Some("string"){continue;}
        for(i,r)in table.rows.iter().enumerate(){
            let edge=json!({"sourceEntityLiteral":r[&from],"targetEntityLiteral":r[&to],"attributedRelation":r[&rel],
                "sourceTableDigest":table.pin,"sourceWitnesses":[witness(table,i,&from,&r[&from]),witness(table,i,&to,&r[&to]),witness(table,i,&rel,&r[&rel])],
                "independentCausalDirectionEstablished":false,"crossSourceEntityIdentityEstablished":false});
            out.push(edge);if out.len()>1024{return Err("E_RESOURCE: narrow original relation evidence".into());}
        }
    }
    Ok(out)
}
fn candidate_paths(edges:&[Value],objective:&str,c:&AtomicBool)->R<Vec<Value>>{
    let terms=words(objective);let mut by_source:BTreeMap<(&str,String),Vec<usize>>=BTreeMap::new();
    for(i,e)in edges.iter().enumerate(){let table=st(e,"sourceTableDigest")?;by_source.entry((table,e["sourceEntityLiteral"].to_string())).or_default().push(i);}
    let mut paths=Vec::new();
    for(i,e)in edges.iter().enumerate(){
        stop(c)?;
        let table=st(e,"sourceTableDigest")?;
        if words(&format!("{} {}",e["sourceEntityLiteral"],e["attributedRelation"])).is_disjoint(&terms)&&
            words(&e["targetEntityLiteral"].to_string()).is_disjoint(&terms){continue;}
        let mut queue=VecDeque::from([(vec![i],BTreeSet::from([e["sourceEntityLiteral"].to_string(),e["targetEntityLiteral"].to_string()]))]);
        while let Some((path,seen))=queue.pop_front(){
            stop(c)?;
            if path.len()>1{
                let trace=path.iter().map(|j|edges[*j].clone()).collect::<Vec<_>>();
                paths.push(json!({"kind":"attributed-directed-relation-path","edges":trace,"causalMechanismEstablished":false,
                    "requiresOriginalIntermediateOutcomeEvidence":true,"alternativeExplanation":"shared driver or omitted intermediate relation"}));
                if paths.len()>=128{return Ok(paths);}
            }
            if path.len()>=5{continue;}
            let last=&edges[*path.last().unwrap()];
            if let Some(next)=by_source.get(&(table,last["targetEntityLiteral"].to_string())){
                for j in next{
                    let entity=edges[*j]["targetEntityLiteral"].to_string();if seen.contains(&entity){continue;}
                    let mut p=path.clone();p.push(*j);let mut s=seen.clone();s.insert(entity);queue.push_back((p,s));
                }
            }
            if queue.len()>256{queue.truncate(256);}
        }
    }
    Ok(paths)
}
fn pointer_overlap(a:&str,b:&str)->bool{a==b||a.strip_prefix(b).is_some_and(|s|s.starts_with('/'))||b.strip_prefix(a).is_some_and(|s|s.starts_with('/'))}
fn goal_impact(q:&Value,a:&Value,b:&Value)->Vec<Value>{
    let d=&q["goalDraft"];let body=&d["body"];if d["digest"]!=sha(&body.to_string())||body["externalEffectsAuthorized"]!=false{return Vec::new();}
    let mut direct=BTreeSet::new();let mut roles=Vec::new();
    for bind in body["inputBindings"].as_array().into_iter().flatten(){
        let source=&bind["source"];
        for x in [a,b]{
            if source["sourceId"]==x["sourceId"]&&source["sourceSha256"]==x["sourceSha256"]&&
                source["originalPointer"].as_str().zip(x["originalPointer"].as_str()).is_some_and(|(a,b)|pointer_overlap(a,b)){
                if let Some(node)=bind["node"].as_str(){direct.insert(node.to_owned());roles.push(json!({"node":node,"inputPath":bind["inputPath"],"originalSource":source}));}
            }
        }
    }
    let mut queue=VecDeque::from_iter(direct.iter().cloned());let mut visited=BTreeSet::new();
    while let Some(n)=queue.pop_front(){if !visited.insert(n.clone()){continue;}
        for e in body["links"].as_array().into_iter().flatten().filter(|e|e["fromNode"]==n){
            if let Some(to)=e["toNode"].as_str(){queue.push_back(to.into());}
        }
    }
    roles.push(json!({"directlyAffectedNodes":direct,"downstreamNodesRequiringRevalidation":visited,"previousApprovalCarriedForward":false}));
    roles
}
fn reconcile(q:&Value,t:&[Table],choice:&Value,review:&Value,c:&AtomicBool)->R<Vec<Value>>{
    let a=t.iter().find(|t|t.pin==choice["leftTable"]["tableDigest"]).ok_or("E_SCOPE: original left table changed")?;
    let b=t.iter().find(|t|t.pin==choice["rightTable"]["tableDigest"]).ok_or("E_SCOPE: original right table changed")?;
    let ak=st(choice,"leftIdentityField")?;let bk=st(choice,"rightIdentityField")?;
    let ai=index(a,ak);let bi=index(b,bk);
    let same_regime=review["sameObservationRegimeReviewed"]==true;
    let regimes=choice["possibleRegimeFields"].as_array().unwrap();
    let mut out=Vec::new();
    // If either source repeats identity, compare only rows having explicit
    // equal regime keys. Never combine unrelated repeated observations.
    for(key,as_)in ai{
        let Some(bs)=bi.get(&key)else{continue;};
        for i in as_{
            for j in bs{
                stop(c)?;
                let temporal_equal=!regimes.is_empty()&&regimes.iter().all(|r|a.rows[i].get(r["left"].as_str().unwrap())==b.rows[*j].get(r["right"].as_str().unwrap()));
                let temporal_diff=!regimes.is_empty()&&!temporal_equal;
                if !temporal_equal&&!temporal_diff&&!same_regime&&(!choice["uniqueIdentityInBoth"].as_bool().unwrap_or(false)){continue;}
                for property in choice["propertyCorrespondences"].as_array().unwrap(){
                    let ap=st(property,"left")?;let bp=st(property,"right")?;
                    let va=&a.rows[i][ap];let vb=&b.rows[*j][bp];
                    if va==vb{continue;}
                    let wa=witness(a,i,ap,va);let wb=witness(b,*j,bp,vb);
                    let status=if temporal_diff{"possible-version-or-state-transition"}else if same_regime||temporal_equal{"same-regime-conflicting-observations"}else{"unresolved-regime-comparability"};
                    let mut conflict=json!({"kind":status,"originalEntityIdentityValueSha256":sha(&key),"logicalProperty":property["role"],
                        "leftObservedValue":va,"rightObservedValue":vb,"leftWitness":wa,"rightWitness":wb,
                        "identityCorrespondenceReviewed":true,"sameRegimeEstablishedByObservation":temporal_equal,
                        "sameRegimeExplicitlyReviewed":same_regime,"independentTruthEstablished":false,
                        "possibleExplanations":[{"kind":"actual-world-state-change","requiresFreshTimeAlignedObservation":true},
                         {"kind":"source-or-measurement-disagreement","requiresIndependentThirdObservation":true},
                         {"kind":"semantic-unit-or-entity-mismatch","requiresExplicitDefinitionAndUnitComparison":true}],
                        "goalImpact":goal_impact(q,&wa,&wb),
                        "nextObservationRequirement":{"logicalRole":property["role"],"sameEntityIdentityRequired":true,
                            "timeAndRegimeBindingRequired":true,"independentReadRequired":true,
                            "expectedValueInvented":false,"originalDisagreeingSources":[a.source["sourceId"].clone(),b.source["sourceId"].clone()]}});
                    conflict["conflictDigest"]=json!(sha(&conflict.to_string()));out.push(conflict);
                    if out.len()>256{return Err("E_RESOURCE: narrow original conflicting observations".into());}
                }
            }
        }
    }
    Ok(out)
}
pub(super) fn study(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let objective=st(q,"objective")?;let t=input(q,c)?;let choices=choices(&t,c)?;
    let edges=logical_relations(&t,c)?;let paths=candidate_paths(&edges,objective,c)?;
    let scope=sha(&json!([objective,&choices,&edges]).to_string());
    let mut conflicts=Vec::new();let mut reviewed=BTreeSet::new();let mut portable=Vec::new();
    if let Some(bindings)=q.get("reviewedEvidenceGraphJoins"){
        if q["evidenceGraphScopeDigest"]!=scope{return Err("E_SCOPE: original evidence graph correspondence changed".into());}
        for r in bindings.as_array().ok_or("E_TYPE: reviewed original graph correspondences")?{
            let pin=st(r,"joinDigest")?;
            if !reviewed.insert(pin)||r["identityAndPropertyCorrespondencesReviewed"]!=true{
                return Err("E_SCOPE: exact reviewed semantic identity and property correspondences required".into());
            }
            let ch=choices.iter().find(|r|r["joinDigest"]==pin).ok_or("E_SCOPE: original graph correspondence not available")?;
            conflicts.extend(reconcile(q,&t,ch,r,c)?);
            portable.push(json!({"leftIdentityRole":ch["leftIdentityField"],"rightIdentityRole":ch["rightIdentityField"],
                "propertyRoles":ch["propertyCorrespondences"],"regimeRoles":ch["possibleRegimeFields"],"requiresFreshRoleBindingAndReview":true}));
            if conflicts.len()>512{return Err("E_RESOURCE: narrow combined evidence graph conflict scope".into());}
        }
    }
    let previous=&q["priorEvidenceGraph"];let revision=if previous.is_null(){Value::Null}else{
        if previous["digest"]!=sha(&previous["body"].to_string())||previous["body"]["originalObjective"]!=objective||
            previous["body"]["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: prior original evidence graph changed".into());}
        let current:BTreeSet<_>=conflicts.iter().filter_map(|r|r["conflictDigest"].as_str()).collect();
        let old=previous["body"]["conflictingOrChangingObservations"].as_array().into_iter().flatten()
            .filter(|r|r["conflictDigest"].as_str().is_some_and(|p|!current.contains(p))).map(|r|r["conflictDigest"].clone()).collect::<Vec<_>>();
        json!({"priorGraphDigest":previous["digest"],"priorConflictReceiptsNotReestablished":old,
            "absenceOfOldConflictIsNotProofOfResolution":true,"requiresIndependentFreshObservation":true})
    };
    let recipe=json!({"schema":"asterion.control.reusable-evidence-reconciliation-skill/1","roleCorrespondences":portable,
        "algorithm":"original-source identity-and-regime-aware reconciliation with attributed directed relation paths",
        "requiresFreshOriginalSourceRoleBindings":true,"historicalValuesRetained":false,"authorityRetained":false});
    let body=json!({"schema":"asterion.control.original-evidence-graph/1","originalObjective":objective,"scopeDigest":scope,
        "sourceTableCount":t.len(),"crossSourceJoinChoices":choices,"reviewedJoinDigests":reviewed,
        "attributedDirectedRelations":edges,"candidateExplanatoryPaths":paths,"conflictingOrChangingObservations":conflicts,
        "revision":revision,"reusableReconciliationSkill":{"body":recipe,"digest":sha(&recipe.to_string())},
        "independentSourceTruthEstablished":false,"causalMechanismEstablished":false,"externalEffectsAuthorized":false});
    Ok(json!({"state":if reviewed.is_empty(){"review-source-evidence-correspondences"}else{"reconciled-original-source-evidence-graph"},
        "body":body,"digest":sha(&body.to_string()),"externalEffectsAuthorized":false}))
}
