//! Shared evidence-to-abstraction and dependency revision. A relation
//! composition is a testable empirical hypothesis, not a causal fact. Learn
//! the rule from explicit relation paths in original fit sources; evaluate
//! held-out original graph episodes separately; retain only role signatures.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: knowledge revision {k}"))}
fn canonical(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn words(s:&str)->BTreeSet<String>{let mut a=String::new();let mut lower=false;for c in s.chars(){if lower&&c.is_uppercase(){a.push(' ');}a.push(if c.is_alphanumeric(){c.to_lowercase().next().unwrap_or(c)}else{' '});lower=c.is_lowercase();}a.split_whitespace().filter(|w|w.len()>1).map(str::to_owned).collect()}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: knowledge abstraction revision".into())}else{Ok(())}}
fn sealed(v:&Value)->Value{json!({"body":v,"digest":sha(&v.to_string())})}
fn exact<'a>(v:&'a Value,schema:&str)->R<&'a Value>{let b=&v["body"];if v["digest"]!=sha(&b.to_string())||b["schema"]!=schema||b["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact original knowledge revision object".into());}Ok(b)}
fn source_inventory(q:&Value)->R<BTreeMap<String,Value>>{
    let mut m=BTreeMap::new();
    for r in q["sourceObservations"].as_array().into_iter().flatten(){
        let id=st(r,"sourceId")?;let raw=st(r,"sourceJson")?;let scope=st(r,"sourceScopeDigest")?;
        if sha(raw)!=st(r,"sourceSha256")?||scope.len()!=64||r["originalSourceSelected"]!=true||r["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: original knowledge source changed".into());}
        if m.insert(id.to_owned(),json!({"sourceId":id,"sourceSha256":r["sourceSha256"],"sourceScopeDigest":scope,
            "sourceKind":r["sourceKind"],"selectedPointers":r["selectedPointers"],"externalEffectsAuthorized":false})).is_some(){return Err("E_SCOPE: duplicate original knowledge source".into());}
    }
    Ok(m)
}
#[derive(Clone)]
struct Edge{table:String,source:String,a:String,b:String,role:String,witness:Value,provider:bool}
fn edges(graph:&Value)->R<Vec<Edge>>{
    let mut out=Vec::new();
    for e in graph["attributedDirectedRelations"].as_array().into_iter().flatten(){
        let w=e["sourceWitnesses"].as_array().filter(|r|!r.is_empty()).ok_or("E_EVIDENCE: original relation witnesses absent")?;
        let source=st(&w[0],"sourceId")?;
        if w.iter().any(|r|r["sourceId"]!=source){return Err("E_INTEGRITY: original directed relationship witness sources changed".into());}
        let role=st(e,"attributedRelation")?;
        if role.len()>128{continue;}
        out.push(Edge{table:st(e,"sourceTableDigest")?.to_owned(),source:source.into(),a:e["sourceEntityLiteral"].to_string(),
            b:e["targetEntityLiteral"].to_string(),role:role.into(),witness:json!(w),provider:w.iter().any(|r|r["providerReportedOnly"]==true)});
        if out.len()>1024{return Err("E_RESOURCE: relation abstraction edge extent".into());}
    }
    Ok(out)
}
#[derive(Clone)]
struct Episode{left:String,right:String,outcomes:BTreeMap<String,Vec<Value>>,source:String,body:String,identity:String,proof:Value,provider:bool}
fn episodes(es:&[Edge],allowed:&BTreeSet<String>,inventory:&BTreeMap<String,Value>,c:&AtomicBool)->R<Vec<Episode>>{
    let mut outgoing:BTreeMap<(&str,&str),Vec<&Edge>>=BTreeMap::new();
    let mut direct:BTreeMap<(&str,&str,&str),Vec<&Edge>>=BTreeMap::new();
    for e in es.iter().filter(|e|allowed.contains(&e.source)){
        outgoing.entry((&e.table,&e.a)).or_default().push(e);direct.entry((&e.table,&e.a,&e.b)).or_default().push(e);
    }
    let mut seen=BTreeSet::new();let mut out=Vec::new();
    for a in es.iter().filter(|e|allowed.contains(&e.source)){
        stop(c)?;
        for b in outgoing.get(&(a.table.as_str(),a.b.as_str())).into_iter().flatten(){
            if a.a==b.b||a.a==a.b||b.a==b.b{continue;}
            let key=sha(&json!([a.table,a.a,a.b,b.b,a.role,b.role]).to_string());
            if !seen.insert(key.clone()){continue;}
            let mut observed=BTreeMap::<String,Vec<Value>>::new();let mut provider=a.provider||b.provider;
            for d in direct.get(&(a.table.as_str(),a.a.as_str(),b.b.as_str())).into_iter().flatten(){
                provider|=d.provider;observed.entry(d.role.clone()).or_default().push(d.witness.clone());
            }
            // No direct observation is unmeasured, not a negative label.
            let body=inventory.get(&a.source).ok_or("E_SCOPE: original relation episode source missing")?["sourceSha256"].as_str().ok_or("E_TYPE: original episode source digest")?.to_owned();
            out.push(Episode{left:a.role.clone(),right:b.role.clone(),outcomes:observed,source:a.source.clone(),body,identity:key,
                proof:json!({"leftEdge":a.witness,"rightEdge":b.witness,"originalEntityTripleSha256":sha(&json!([a.a,a.b,b.b]).to_string())}),provider});
            if out.len()>8192{return Err("E_RESOURCE: narrow original graph relation episode scope".into());}
        }
    }
    Ok(out)
}
fn signatures(es:&[Edge],allowed:&BTreeSet<String>)->BTreeMap<String,Value>{
    let mut grouped:BTreeMap<String,Vec<&Edge>>=BTreeMap::new();
    for e in es.iter().filter(|e|allowed.contains(&e.source)){grouped.entry(e.role.clone()).or_default().push(e);}
    grouped.into_iter().map(|(role,v)|{
        let mut out=BTreeSet::new();let mut inc=BTreeSet::new();for e in &v{out.insert((e.table.as_str(),e.a.as_str()));inc.insert((e.table.as_str(),e.b.as_str()));}
        let n=v.len().max(1) as f64;
        (role,json!({"uniqueProducerRatio":out.len() as f64/n,"uniqueConsumerRatio":inc.len() as f64/n,
            "selfRelationFraction":v.iter().filter(|e|e.a==e.b).count() as f64/n,"relationDirectionDeclared":true}))
    }).collect()
}
fn summarize(eps:&[Episode],left:&str,right:&str,target:&str)->Value{
    let mut success=Vec::new();let mut rivals=Vec::new();let mut unanswered=0usize;let mut bodies=BTreeSet::new();
    for e in eps.iter().filter(|e|e.left==left&&e.right==right){
        if e.outcomes.is_empty(){unanswered+=1;continue;}
        bodies.insert(e.source.clone());
        let w=json!({"sourceId":e.source,"sourceSha256":e.body,"episodeDigest":e.identity,"pathWitness":e.proof,
            "observedDirectRelationWitnesses":e.outcomes,"providerReportedOnly":e.provider});
        if e.outcomes.contains_key(target){success.push(w);}else{rivals.push(w);}
    }
    json!({"supportingOriginalEpisodeCount":success.len(),"observedAlternativeDirectRelationEpisodeCount":rivals.len(),
        "unmeasuredDirectRelationEpisodeCount":unanswered,"distinctSourceCount":bodies.len(),"supportingOriginalEpisodes":success.into_iter().take(24).collect::<Vec<_>>(),
        "alternativeOriginalEpisodes":rivals.into_iter().take(24).collect::<Vec<_>>(),"absenceOfPredictedRelationNotTreatedAsNegative":true,
        "relationExclusivityNotEstablished":true,"causalDirectionIndependentlyEstablished":false})
}
fn abstractions(fit:&[Episode],sig:&BTreeMap<String,Value>,c:&AtomicBool)->R<Vec<Value>>{
    let mut roles=BTreeMap::<(String,String,String),usize>::new();
    for e in fit{
        stop(c)?;
        for label in e.outcomes.keys(){*roles.entry((e.left.clone(),e.right.clone(),label.clone())).or_default()+=1;}
    }
    let mut result=Vec::new();
    for ((l,r,t),support) in roles{
        stop(c)?;if support<2{continue;}
        let s=summarize(fit,&l,&r,&t);
        let alternatives=s["observedAlternativeDirectRelationEpisodeCount"].as_u64().unwrap_or(0) as usize;
        let rank=support*100/(support+alternatives).max(1);
        let recipe=json!({"schema":"asterion.control.relational-discriminative-abstraction/1",
            "leftRole":l,"rightRole":r,"predictedObservedDirectRole":t,
            "structuralRoleSignatures":{"left":sig[&l],"right":sig[&r],"outcome":sig[&t]},
            "constructiveInterpretation":"two directed observed relation edges over an entity triple nominate a possible direct relation",
            "requiresExplicitFreshRoleCorrespondence":true,"requiresIndependentFreshRelationOutcome":true,
            "historicalValuesRetained":false,"causalTruthEstablished":false,"externalEffectsAuthorized":false});
        let mut row=json!({"abstraction":sealed(&recipe),"constructionEvidence":s,"rank":rank,
            "independentAssessmentEstablished":false,"candidateRuleNotCausalFact":true});
        row["candidateDigest"]=json!(sha(&row.to_string()));result.push(row);
        if result.len()>256{return Err("E_RESOURCE: narrow original relation abstraction candidates".into());}
    }
    result.sort_by(|a,b|b["rank"].as_u64().cmp(&a["rank"].as_u64()).then_with(||b["constructionEvidence"]["supportingOriginalEpisodeCount"].as_u64().cmp(&a["constructionEvidence"]["supportingOriginalEpisodeCount"].as_u64())));
    result.truncate(64);Ok(result)
}
fn transfer_choices(recipe:&Value,sig:&BTreeMap<String,Value>)->Vec<Value>{
    let old=[recipe["leftRole"].as_str().unwrap_or(""),recipe["rightRole"].as_str().unwrap_or(""),recipe["predictedObservedDirectRole"].as_str().unwrap_or("")];
    let patterns=["left","right","outcome"];
    let mut beam=vec![(0f64,Vec::<String>::new())];
    for i in 0..3{
        let mut next=Vec::new();
        for(score,mapping)in beam{
            for(new,shape)in sig{
                // Preserve repeated or distinct roles in the abstraction.
                if (0..i).any(|j|(mapping[j]==*new)!=(old[j]==old[i])){continue;}
                let original=&recipe["structuralRoleSignatures"][patterns[i]];
                let d=["uniqueProducerRatio","uniqueConsumerRatio","selfRelationFraction"].iter()
                    .map(|k|(original[*k].as_f64().unwrap_or(0.)-shape[*k].as_f64().unwrap_or(0.)).abs()).sum::<f64>();
                let rank=if canonical(old[i])==canonical(new){6.}else{words(old[i]).intersection(&words(new)).count() as f64};
                let mut m=mapping.clone();m.push(new.clone());next.push((score+rank-d,m));
            }
        }
        next.sort_by(|a,b|b.0.total_cmp(&a.0).then_with(||a.1.cmp(&b.1)));next.truncate(32);beam=next;
    }
    beam.into_iter().map(|(rank,m)|{
        let mut x=json!({"leftRole":m[0],"rightRole":m[1],"outcomeRole":m[2],"structuralAndLexicalRoleScore":rank,
            "outcomeComparisonPerformed":false,"requiresExactRoleCorrespondenceReview":true});
        x["transferDigest"]=json!(sha(&x.to_string()));x
    }).collect()
}
fn dependency_revision(q:&Value,inventory:&BTreeMap<String,Value>,graph:&Value)->R<Value>{
    let mut changed=BTreeSet::new();let mut missing=BTreeSet::new();let mut changes=Vec::new();
    if let Some(previous)=q.get("priorKnowledgeRevision").filter(|v|!v.is_null()){
        let b=exact(previous,"asterion.control.knowledge-competence-revision/1")?;
        if b["originalObjective"]!=q["objective"]{return Err("E_SCOPE: previous knowledge objective mismatch".into());}
        for (id,old) in b["sourceInventory"].as_object().into_iter().flatten(){
            if let Some(new)=inventory.get(id){
                if old!=new{changed.insert(id.clone());changes.push(json!({"sourceId":id,"previousSource":old,"currentSource":new,"kind":"original-source-revision"}));}
            }else{missing.insert(id.clone());changes.push(json!({"sourceId":id,"previousSource":old,"kind":"original-source-not-currently-selected","absenceIsNotFalsification":true}));}
        }
    }
    let mut disputed=BTreeSet::new();
    for r in graph["conflictingOrChangingObservations"].as_array().into_iter().flatten(){
        if r["kind"]=="same-regime-conflicting-observations"{
            for w in [&r["leftWitness"],&r["rightWitness"]]{if let Some(id)=w["sourceId"].as_str(){disputed.insert(id.to_owned());}}
        }
    }
    let mut skill_rows=Vec::new();let mut affected=BTreeSet::new();
    for (name,cap) in q["skills"].as_object().into_iter().flatten(){
        super::native_skill::validate_capsule(cap)?;
        let b=&cap["body"];let mut reasons=Vec::new();
        let roots=b["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str)
            .chain(std::iter::once(st(b,"creationSource")?)).chain(b["stages"].as_array().into_iter().flatten().filter_map(|s|s["sourceRoot"].as_str())).collect::<BTreeSet<_>>();
        for root in roots{
            if changed.contains(root)||disputed.contains(root)||missing.contains(root){reasons.push(json!({"sourceRoot":root,"kind":"source-root-revalidation"}));}
        }
        for stage in b["stages"].as_array().into_iter().flatten(){
            for s in stage["originalEvidenceSources"].as_array().into_iter().flatten(){
                let id=st(s,"sourceId")?;
                let state=if disputed.contains(id){"original-source-disputed"}else if let Some(now)=inventory.get(id){
                    if now["sourceSha256"]==s["sourceSha256"]&&now["sourceScopeDigest"]==s["sourceScopeDigest"]{"current-source-matches"}else{"original-source-pin-changed"}
                }else{"original-source-not-currently-selected"};
                if state!="current-source-matches"{reasons.push(json!({"source":s,"kind":state,"stageId":stage["id"]}));}
            }
        }
        if !reasons.is_empty(){affected.insert(st(cap,"digest")?.to_owned());skill_rows.push(json!({"skillName":name,"skillDigest":cap["digest"],"revalidationReasons":reasons,
            "freshOriginalOutcomeAssessmentRequired":true,"skillDeletedOrAuthorityChanged":false}));}
    }
    // A composite may not directly retain an old qualification receipt,
    // but its immutable source capsule digests describe the dependency.
    let mut extended=true;
    while extended{
        extended=false;
        for(name,cap) in q["skills"].as_object().into_iter().flatten(){
            let pin=st(cap,"digest")?;if affected.contains(pin){continue;}
            let broken=cap["body"]["sourceSkillCapsules"].as_array().into_iter().flatten().filter(|r|r["sourceSkillDigest"].as_str().is_some_and(|p|affected.contains(p))).collect::<Vec<_>>();
            if !broken.is_empty(){affected.insert(pin.into());extended=true;skill_rows.push(json!({"skillName":name,"skillDigest":pin,
                "dependentOriginalSkillCapsules":broken,"freshOriginalOutcomeAssessmentRequired":true,"skillDeletedOrAuthorityChanged":false}));}
        }
    }
    let mut goal_rows=Vec::new();
    let d=&q["goalDraft"];
    if !d.is_null(){
        let b=exact(d,"asterion.control.goal-backward-workflow-draft/1")?;
        let mut direct=BTreeSet::new();
        for n in b["nodes"].as_array().into_iter().flatten(){if n["capabilityDigest"].as_str().is_some_and(|p|affected.contains(p)){direct.insert(st(n,"id")?.to_owned());}}
        for r in b["inputBindings"].as_array().into_iter().flatten(){
            if r["source"]["sourceId"].as_str().is_some_and(|p|changed.contains(p)||missing.contains(p)||disputed.contains(p)){
                direct.insert(st(r,"node")?.to_owned());
            }
        }
        let mut queue=VecDeque::from_iter(direct.iter().cloned());let mut visited=BTreeSet::new();
        while let Some(n)=queue.pop_front(){if !visited.insert(n.clone()){continue;}for e in b["links"].as_array().into_iter().flatten().filter(|e|e["fromNode"]==n){queue.push_back(st(e,"toNode")?.to_owned());}}
        if !visited.is_empty(){goal_rows.push(json!({"goalDraftDigest":d["digest"],"directlyAffectedNodes":direct,
            "downstreamRevalidationRequired":visited,"originalObjectiveRetained":b["originalObjective"],"previousApprovalDoesNotCarry":true}));}
    }
    Ok(json!({"sourceChanges":changes,"sourceDisputes":disputed,"affectedSkills":skill_rows,"affectedGoals":goal_rows,
      "unselectedSourceIsNotDisproved":true,"noAutomaticMemoryDeletionOrActivation":true,"previousAuthorityNotCarriedForward":true}))
}
pub(super) fn revise(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let graph=super::research_evidence_graph::study(q,c)?;
    revise_from_current_graph(q,&graph,c)
}
/// Use only the exact graph the shared original evidence engine just
/// produced in the same source scope. Internal callers can compare roles
/// and revalidate several methods without decoding the same sources again.
pub(super) fn revise_from_current_graph(q:&Value,graph:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let objective=st(q,"objective")?;
    let inventory=source_inventory(q)?;
    let body=exact(graph,"asterion.control.original-evidence-graph/1")?;
    if body["originalObjective"]!=objective||body["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: original current evidence graph objective changed".into());}
    let es=edges(body)?;
    let fit:BTreeSet<_>=q["fitSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
    let eval:BTreeSet<_>=q["evaluationSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
    if !fit.is_disjoint(&eval)||fit.iter().chain(eval.iter()).any(|id|!inventory.contains_key(id)){return Err("E_SCOPE: distinct currently selected original fit and assessment sources".into());}
    let fit_bodies:BTreeSet<_>=fit.iter().map(|id|inventory[id]["sourceSha256"].to_string()).collect();
    if eval.iter().any(|id|fit_bodies.contains(&inventory[id]["sourceSha256"].to_string())){return Err("E_SCOPE: identical original fit and assessment source bodies".into());}
    let fit_eps=episodes(&es,&fit,&inventory,c)?;let eval_eps=episodes(&es,&eval,&inventory,c)?;
    let sig=signatures(&es,&fit);
    let candidates=abstractions(&fit_eps,&sig,c)?;
    let mut selected=Value::Null;let mut mapping_options=Vec::new();let mut outcome=Value::Null;
    let prior=q.get("transferAbstraction").filter(|v|!v.is_null());
    if let Some(candidate)=q["selectedAbstractionDigest"].as_str(){
        let row=candidates.iter().find(|r|r["candidateDigest"]==candidate).ok_or("E_SCOPE: exact source-derived abstraction candidate required")?;
        selected=row["abstraction"].clone();
    }else if let Some(previous)=prior{
        exact(previous,"asterion.control.relational-discriminative-abstraction/1")?; selected=previous.clone();
    }
    if !selected.is_null(){
        let recipe=exact(&selected,"asterion.control.relational-discriminative-abstraction/1")?;
        mapping_options=transfer_choices(recipe,&signatures(&es,&eval));
        let scope=sha(&json!([selected["digest"],&mapping_options,eval.iter().map(|id|&inventory[id]).collect::<Vec<_>>()]).to_string());
        if let Some(pin)=q["selectedTransferDigest"].as_str(){
            if eval.is_empty()||q["abstractionTransferScopeDigest"]!=scope{return Err("E_SCOPE: exact fresh relation role mapping and assessment scope".into());}
            let mapping=mapping_options.iter().find(|r|r["transferDigest"]==pin).ok_or("E_SCOPE: unreviewed abstraction role correspondence")?;
            let compared=summarize(&eval_eps,st(mapping,"leftRole")?,st(mapping,"rightRole")?,st(mapping,"outcomeRole")?);
            let fresh_independent=compared["supportingOriginalEpisodes"].as_array().is_some_and(|a|a.iter().all(|e|e["providerReportedOnly"]!=true))&&
                compared["alternativeOriginalEpisodes"].as_array().is_some_and(|a|a.iter().all(|e|e["providerReportedOnly"]!=true));
            outcome=json!({"selectedFreshRoleMapping":mapping,"freshSourceComparison":compared,
                "freshIndependentSupportEstablished":fresh_independent&&compared["supportingOriginalEpisodeCount"].as_u64().unwrap_or(0)>=2,
                "counterexampleOrCompetingRelationObserved":compared["observedAlternativeDirectRelationEpisodeCount"].as_u64().unwrap_or(0)>0,
                "newEvidenceRequiredForCausalDirection":true,"reusableAbstractionQualifiedAsCausalMechanism":false});
        }else{outcome=json!({"state":"review-fresh-abstraction-role-mapping","abstractionTransferScopeDigest":scope,"mappingChoices":mapping_options});}
    }
    let dependencies=dependency_revision(q,&inventory,body)?;
    let improvement_contracts=super::knowledge_improvement::proposals(q,&dependencies,c)?;
    let revision=json!({"schema":"asterion.control.knowledge-competence-revision/1","originalObjective":objective,
        "sourceInventory":inventory,"currentOriginalEvidenceGraphDigest":graph["digest"],"sourceDisjointFitSources":fit,"sourceDisjointAssessmentSources":eval,
        "learnedCandidateAbstractions":candidates,"selectedReusableAbstraction":selected,"freshRelationRoleTransfer":outcome,
        "dependencyRevision":dependencies,"improvementContracts":improvement_contracts,"priorKnowledgeRevisionDigest":q["priorKnowledgeRevision"]["digest"],
        "independentCausalTruthEstablished":false,"externalEffectsAuthorized":false,"automaticActivationAuthorized":false});
    Ok(json!({"state":"review-original-knowledge-and-competence-revision","body":revision,"digest":sha(&revision.to_string()),
        "externalEffectsAuthorized":false,"originalEvidenceGraph":graph}))
}
