//! Cognition failure discovery from exact retained ordinary execution and
//! original user correction. Trace the actual source obligation contract,
//! inspect authorized repository declarations and call edges, formulate
//! source-bound cross-component repair objectives and independent replay
//! obligations. Static relevance is not proof of a defect.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
use syn::{visit::{self,Visit},ExprCall,ExprMethodCall,LitStr,Item,ItemFn,ImplItem};
type R<T>=Result<T,String>;
#[path="cognition_failure_convergence.rs"] mod cognition_failure_convergence;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: cognition failure observation {k}"))}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: original cognition failure diagnosis".into())}else{Ok(())}}
fn words(s:&str)->BTreeSet<String>{let mut a=String::new();let mut lower=false;for c in s.chars(){if lower&&c.is_uppercase(){a.push(' ');}a.push(if c.is_alphanumeric(){c.to_lowercase().next().unwrap_or(c)}else{' '});lower=c.is_lowercase();}a.split_whitespace().filter(|w|w.len()>2&&!matches!(*w,"the"|"and"|"for"|"with"|"that"|"from"|"this"|"was"|"has"|"are")).map(str::to_owned).collect()}
fn objective(text:&str,memory:u64,c:&AtomicBool)->R<Value>{
    let model=control_language_structure::embedded::model(memory)?;
    let semantic=control_language_structure::embedded_semantic::model(model,memory)?;
    let boundary=control_language_structure::embedded_boundary::model(memory)?;
    control_language_structure::objective::formulate_document(model,Some(semantic),Some(boundary),text,&[],memory,c)
}
#[derive(Default)]
struct Calls{calls:BTreeSet<String>,literals:BTreeSet<String>}
impl<'ast> Visit<'ast> for Calls{
    fn visit_expr_call(&mut self,n:&'ast ExprCall){
        if let syn::Expr::Path(p)=n.func.as_ref(){self.calls.insert(p.path.segments.iter().map(|s|s.ident.to_string()).collect::<Vec<_>>().join("::"));}
        visit::visit_expr_call(self,n);
    }
    fn visit_expr_method_call(&mut self,n:&'ast ExprMethodCall){
        self.calls.insert(n.method.to_string());visit::visit_expr_method_call(self,n);
    }
    fn visit_lit_str(&mut self,n:&'ast LitStr){let x=n.value();if x.len()<=256&&self.literals.len()<256{self.literals.insert(x);}}
}
#[derive(Clone)]
struct Node{key:String,root:String,path:String,manifest:String,file_sha:String,name:String,qualified:String,calls:BTreeSet<String>,literals:BTreeSet<String>}
fn append_fn(out:&mut Vec<Node>,root:&str,manifest:&str,path:&str,file_sha:&str,prefix:&str,name:&str,body:&syn::Block,c:&AtomicBool)->R<()>{
    stop(c)?;let mut scan=Calls::default();scan.visit_block(body);
    let qualified=if prefix.is_empty(){name.into()}else{format!("{prefix}::{name}")};
    let key=sha(&json!([root,path,qualified,file_sha]).to_string());
    out.push(Node{key,root:root.into(),path:path.into(),manifest:manifest.into(),file_sha:file_sha.into(),name:name.into(),qualified,calls:scan.calls,literals:scan.literals});
    if out.len()>4096{return Err("E_RESOURCE: narrow reviewed cognition source declaration scope".into());}Ok(())
}
fn declarations(items:&[Item],root:&str,manifest:&str,path:&str,file_sha:&str,prefix:&str,out:&mut Vec<Node>,c:&AtomicBool)->R<()>{
    for item in items{
        stop(c)?;
        match item{
            Item::Fn(ItemFn{sig,block,..})=>append_fn(out,root,manifest,path,file_sha,prefix,&sig.ident.to_string(),block,c)?,
            Item::Mod(m)=>if let Some((_,items))=&m.content{
                let p=if prefix.is_empty(){m.ident.to_string()}else{format!("{prefix}::{}",m.ident)};
                declarations(items,root,manifest,path,file_sha,&p,out,c)?;
            },
            Item::Impl(i)=>{
                let qual=match i.self_ty.as_ref(){syn::Type::Path(p)=>p.path.segments.last().map(|s|s.ident.to_string()).unwrap_or_default(),_=>String::new()};
                let p=format!("{prefix}::{qual}");
                for item in &i.items{if let ImplItem::Fn(f)=item{append_fn(out,root,manifest,path,file_sha,&p,&f.sig.ident.to_string(),&f.block,c)?;}}
            }
            _=>{}
        }
    }
    Ok(())
}
fn unified_deficiency<'a>(q:&'a Value,observation:&Value)->R<Option<&'a Value>>{let record=&q["actualUnifiedExperienceDeficiency"];if record.is_null(){return Ok(None);}let b=&record["body"];
 if q["hostOriginalUnifiedExperienceDeficiencyRevalidated"]!=true||record["digest"]!=sha(&b.to_string())||b["schema"]!="asterion.control.actual-native-unfulfilled-competence-observation/1"||b["originalObjectiveDigest"]!=observation["body"]["originalObjectiveSha256"]||b["stateWasHypotheticalSearchState"]!=true||b["historicalValuesRetained"]!=false||b["actualWorldOutcomeEstablished"]!=false||b["externalEffectsAuthorized"]!=false||b["sourceDependencies"].as_array().is_none_or(|a|a.is_empty())||b["originalIndependentSourcePins"].as_array().is_none_or(|a|a.is_empty())||b["actualUnfulfilledTypedRoles"].as_array().is_none_or(|a|a.is_empty()||a.len()>64){return Err("E_SCOPE: exact source-bound unified native experience deficiency required".into());}Ok(Some(record))}
fn deficiency_symbols(record:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();for row in record["body"]["actualUnfulfilledTypedRoles"].as_array().into_iter().flatten(){if let Some(p)=row["unfulfilledObjectiveRole"]["actualPredicateSymbol"].as_str().filter(|s|!s.is_empty()&&s.len()<=192){out.insert(p.into());}for p in row["candidateProducers"].as_array().into_iter().flatten(){if let Some(s)=p["actualOriginalCandidateOperator"].as_str().filter(|s|!s.is_empty()&&s.len()<=192){out.insert(s.into());}for need in p["missingPrerequisiteRoles"].as_array().into_iter().flatten(){if let Some(s)=need["role"]["actualPredicateSymbol"].as_str().filter(|s|!s.is_empty()&&s.len()<=192){out.insert(s.into());}}}}out}
fn source_nodes(q:&Value,c:&AtomicBool)->R<Vec<Node>>{
    let mut out=Vec::new();let mut roots=BTreeSet::new();
    let failure=&q["failureObservation"]["body"];
    let mut terms=words(&format!("{} {}",failure["originalObjective"],failure["selectedOriginalCorrection"]));
    let typed_symbols=deficiency_symbols(&q["actualUnifiedExperienceDeficiency"]);let mut routes=BTreeSet::new();if let Some(r)=failure["actualWorkOperation"].as_str(){routes.insert(r.to_owned());}for row in q["additionalOriginalFailureObservations"].as_array().into_iter().flatten().take(7){let b=&row["failureObservation"]["body"];terms.extend(words(&format!("{} {}",b["originalObjective"],b["selectedOriginalCorrection"])));if let Some(r)=b["actualWorkOperation"].as_str(){routes.insert(r.to_owned());}}
    for row in q["reviewedSourceRepositories"].as_array().into_iter().flatten(){
        stop(c)?;let root=st(row,"sourceRoot")?;
        if !roots.insert(root){return Err("E_SCOPE: duplicate selected original cognition repository".into());}
        let files=row["snapshot"]["files"].as_array().ok_or("E_SCOPE: exact selected source repository snapshot required")?;
        let mut hashes=BTreeMap::new();let mut count=0usize;
        for f in files{
            let path=st(f,"path")?;let source=f["source"].as_str().ok_or("E_SCOPE: original source text")?;let digest=sha(source);
            if f.get("sha256").is_some_and(|p|p!=&json!(digest))||hashes.insert(path,digest).is_some(){return Err("E_INTEGRITY: original native cognition repository source changed".into());}
            count=count.saturating_add(source.len());if count>96*1024*1024{return Err("E_RESOURCE: narrow original cognition repository source scope".into());}
        }
        let manifest=sha(&json!(hashes).to_string());
        // A whole Control archive may contain thousands of source
        // declarations. Rank files from the actual original route and
        // obligation words before static call inspection; disclose extent.
        let mut ranked=Vec::new();
        for f in files{
            stop(c)?;let path=st(f,"path")?;if !path.ends_with(".rs"){continue;}
            let source=f["source"].as_str().ok_or("E_SCOPE: original source text")?;
            let named=terms.intersection(&words(path)).count();
            let text_terms=terms.iter().filter(|w|source.contains(w.as_str())).count();
            let score=if routes.iter().any(|route|!route.is_empty()&&source.contains(route.as_str())){10000}else{0}+typed_symbols.iter().filter(|s|source.contains(s.as_str())).count()*500+named*50+text_terms;
            ranked.push((score,path,source));
        }
        ranked.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(b.1)));
        for(_,path,source)in ranked.into_iter().take(96){
            stop(c)?;if out.len()>3600{break;}
            let ast=match syn::parse_file(source){Ok(a)=>a,Err(_)=>continue};
            let module=path.trim_end_matches(".rs").replace('/',"::");
            declarations(&ast.items,root,&manifest,path,&sha(source),&module,&mut out,c)?;
        }
    }
    Ok(out)
}
fn call_graph(nodes:&[Node])->Vec<(usize,usize,String)>{
    let mut by:BTreeMap<&str,Vec<usize>>=BTreeMap::new();
    for(i,n)in nodes.iter().enumerate(){by.entry(&n.name).or_default().push(i);}
    let mut edges=Vec::new();
    for(i,n)in nodes.iter().enumerate(){
        for called in &n.calls{
            let suffix=called.rsplit("::").next().unwrap_or(called);
            let Some(matches)=by.get(suffix)else{continue;};
            let local=matches.iter().copied().filter(|j|nodes[*j].root==n.root&&nodes[*j].path==n.path).collect::<Vec<_>>();
            // Only unique exact or unique same-file declarations. Ambiguous
            // method calls are intentionally not invented as dependencies.
            let target=if called.contains("::"){
                let candidates=matches.iter().copied().filter(|j|nodes[*j].qualified.ends_with(called)).collect::<Vec<_>>();
                if candidates.len()==1{Some(candidates[0])}else if local.len()==1{Some(local[0])}else{None}
            }else if local.len()==1{Some(local[0])}else if matches.len()==1{Some(matches[0])}else{None};
            if let Some(j)=target.filter(|j|*j!=i){edges.push((i,j,called.clone()));}
        }
    }
    edges
}
fn node_ref(n:&Node)->Value{json!({"sourceRoot":n.root,"sourceManifestDigest":n.manifest,"originalFilePath":n.path,
    "originalFileSha256":n.file_sha,"originalSymbol":n.qualified,"declarationDigest":n.key})}
fn gate(v:&Value)->Option<&str>{v.as_str().filter(|s|!s.is_empty()&&s.len()<=192&&s.chars().all(|c|c.is_ascii_alphanumeric()||matches!(c,'-'|'_'|'.'|':'|'/')))}
fn compact_replay_witness(failure:&Value,state:&Value)->R<Value>{
 let receipts=state["receipts"].as_array().ok_or("E_EVIDENCE: actual isolated replay receipts")?;
 let turns=receipts.iter().map(|r|json!({"originalRequestId":r["originalRequestId"],"actualReplyId":r["actualReplyId"],"originalReplySha256":r["originalReplySha256"],"actualReplayReplySha256":r["actualReplayReplySha256"],"actualReplyBytesReproduced":r["actualReplyBytesReproduced"],"actualNativeState":gate(&r["actualNativeState"]),"actualNativePhase":gate(&r["actualNativePhase"]),"actualNativeMeaningAct":gate(&r["actualNativeMeaning"]["act"]),"actualNativeMeaningComposition":gate(&r["actualNativeMeaning"]["composition"]),"actualNativeAnswerStatus":gate(&r["actualNativeAnswerStatus"]),"actualNativeBlockerKind":gate(&r["actualNativeBlocker"]["kind"]),"actualNativeMeaningDigest":sha(&r["actualNativeMeaning"].to_string()),"actualNativeBlockerDigest":sha(&r["actualNativeBlocker"].to_string()),"worldEffectsExecuted":r["worldEffectsExecuted"]})).collect::<Vec<_>>();
 let body=json!({"schema":"asterion.control.actual-isolated-replay-boundary-evidence/1","originalFailureDigest":failure["digest"],"exactReplayKernelSourcePin":state["exactReplayKernelSourcePin"],"actualTurnWitnesses":turns,"historicalContextIdentityEstablished":false,"originalExpectedOutcomeIndependentlyEstablished":false,"rawOriginalOrReplayTextRetained":false,"externalEffectsAuthorized":false});
 Ok(json!({"body":body,"digest":sha(&body.to_string())}))
}
fn reviewed_replay<'a>(q:&'a Value,observation:&Value)->R<Option<&'a Value>>{
 let evidence=&q["actualReplayBoundaryEvidence"];if evidence.is_null(){return Ok(None);}let b=&evidence["body"];let original=&observation["body"];
 let rows=b["actualTurnWitnesses"].as_array().ok_or("E_EVIDENCE: actual replay turn witnesses")?;let prefix=original["selectedReplayPrefix"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 if b["schema"]!="asterion.control.actual-isolated-replay-boundary-evidence/1"||evidence["digest"]!=sha(&b.to_string())||b["originalFailureDigest"]!=observation["digest"]||b["exactReplayKernelSourcePin"]!=q["actualReplayKernelSourcePin"]||
  !b["exactReplayKernelSourcePin"].as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit()))||q["hostOriginalReplayScopeRevalidated"]!=true||b["historicalContextIdentityEstablished"]!=false||b["originalExpectedOutcomeIndependentlyEstablished"]!=false||b["rawOriginalOrReplayTextRetained"]!=false||b["externalEffectsAuthorized"]!=false||rows.len()!=prefix.len()+1{
  return Err("E_SCOPE: exact host-revalidated original isolated replay boundary evidence required".into());}
 for(i,row)in rows.iter().enumerate(){let turn=prefix.get(i).unwrap_or(original);let pin=if i<prefix.len(){&turn["originalReplySha256"]}else{&turn["actualDeliveredTextSha256"]};
  if row["originalRequestId"]!=turn["originalRequestId"]||row["actualReplyId"]!=turn["actualReplyId"]||row["originalReplySha256"]!=*pin||row["worldEffectsExecuted"]!=false||row["actualReplyBytesReproduced"].as_bool()!=Some(row["actualReplayReplySha256"]==*pin)||
    ["actualReplayReplySha256","actualNativeMeaningDigest","actualNativeBlockerDigest"].iter().any(|k|row[*k].as_str().is_none_or(|p|p.len()!=64||!p.bytes().all(|b|b.is_ascii_hexdigit()))){return Err("E_INTEGRITY: exact replayed original turn identity changed".into());}
 }
 Ok(Some(evidence))
}
fn replay_gates(replay:Option<&Value>)->(BTreeSet<String>,bool){
 let Some(rows)=replay.and_then(|r|r["body"]["actualTurnWitnesses"].as_array())else{return(BTreeSet::new(),false);};let reproduced=rows.iter().all(|r|r["actualReplyBytesReproduced"]==true);
 let Some(last)=rows.last()else{return(BTreeSet::new(),false);};
 let terms=["actualNativeState","actualNativePhase","actualNativeMeaningAct","actualNativeMeaningComposition","actualNativeAnswerStatus","actualNativeBlockerKind"].iter().filter_map(|k|gate(&last[*k])).filter(|s|!matches!(*s,"done"|"completed"|"running"|"ok"|"failed"|"blocked"|"unresolved")).map(str::to_owned).collect();(terms,reproduced)
}
fn source_diagnosis(nodes:&[Node],edges:&[(usize,usize,String)],observation:&Value,objective:&str,correction:&str,replay:Option<&Value>,c:&AtomicBool)->R<Vec<Value>>{
    let route=observation["actualWorkOperation"].as_str().unwrap_or("");
    let terms=words(&format!("{objective} {correction}"));let(gates,reproduced)=replay_gates(replay);
    let mut seeds=Vec::new();
    for(i,n)in nodes.iter().enumerate(){
        stop(c)?;
        let route_match=!route.is_empty()&&n.literals.contains(route);
        let role_words=words(&n.qualified);
        let overlap=terms.intersection(&role_words).count();
        let literal_overlap=n.literals.iter().map(|l|terms.intersection(&words(l)).count()).max().unwrap_or(0);
        let gate_matches=gates.intersection(&n.literals).cloned().collect::<BTreeSet<_>>();
        let score=(if route_match{120}else{0})+overlap*10+literal_overlap.min(4)*3+gate_matches.len().min(3)*if reproduced{90}else{30};
        if score>0{seeds.push((score,i,route_match,gate_matches));}
    }
    seeds.sort_by(|a,b|b.0.cmp(&a.0));seeds.truncate(16);
    let mut scores=BTreeMap::<usize,(usize,Vec<Value>)>::new();
    for(score,seed,route,gate_matches) in seeds{
        let mut queue=VecDeque::from([(seed,0usize,Vec::<Value>::new())]);let mut seen=BTreeSet::new();
        while let Some((i,d,path))=queue.pop_front(){
            stop(c)?;if d>3||!seen.insert(i){continue;}
            let rank=score/(d+1);
            let e=scores.entry(i).or_insert((0,vec![]));e.0=e.0.max(rank);
            if e.1.len()<8{e.1.push(json!({"seed":node_ref(&nodes[seed]),"exactOriginalWorkOperationLiteralMatched":route,
                "actualReplayBoundaryLiteralMatches":gate_matches,"selectedOriginalRepliesReproducedInIsolatedReplay":reproduced,"actualReplayEvidenceDigest":replay.map(|r|&r["digest"]),
                "actualCallPath":path,"staticRelevanceOnly":true,"runtimeCallPathEstablished":false}));}
            for(a,b,call) in edges{
                let next=if *a==i{Some((*b,"callee"))}else if *b==i{Some((*a,"caller"))}else{None};
                if let Some((j,dir))=next{if seen.contains(&j){continue;}let mut p=path.clone();p.push(json!({"direction":dir,"actualCall":call,
                    "from":node_ref(&nodes[*a]),"to":node_ref(&nodes[*b])}));queue.push_back((j,d+1,p));}
            }
            if queue.len()>256{queue.truncate(256);}
        }
    }
    let mut ranked=scores.into_iter().map(|(i,(rank,witness))|json!({"component":node_ref(&nodes[i]),"rank":rank,"relevanceWitnesses":witness,
        "actualRuntimeDefectEstablished":false,"requiresOriginalBehaviorReplay":true})).collect::<Vec<_>>();
    ranked.sort_by(|a,b|b["rank"].as_u64().cmp(&a["rank"].as_u64()));ranked.truncate(24);Ok(ranked)
}
pub(super) fn discover(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let observation=&q["failureObservation"];let body=&observation["body"];
    if observation["digest"]!=sha(&body.to_string())||body["schema"]!="asterion.control.retained-cognition-failure-observation/1"||
        body["externalEffectsAuthorized"]!=false||body["hostOriginalConversationRevalidated"]!=true{
        return Err("E_SCOPE: exact retained original ordinary cognition failure observation required".into());
    }
    let original=st(body,"originalObjective")?;
    let actual=body["actualDeliveredText"].as_str().unwrap_or("");
    let correction=body["selectedOriginalCorrection"].as_str().unwrap_or("");
    if original.len()>8192||actual.len()>16384||correction.len()>8192{return Err("E_RESOURCE: original cognition failure extent".into());}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    let original_semantics=objective(original,memory,c)?;
    let correction_semantics=if correction.is_empty(){Value::Null}else{objective(correction,memory,c)?};
    let contract=&original_semantics["sourceObligationContract"];
    let mut traces=Vec::new();let observed_tokens=words(actual);
    for o in contract["candidateObligations"].as_array().into_iter().flatten(){
        for r in o["originalArgumentRoles"].as_array().into_iter().flatten(){
            let literal=r["originalText"].as_str().unwrap_or("");
            let w=words(literal);
            if !w.is_empty()&&w.is_subset(&observed_tokens){traces.push(json!({"originalSpan":r["originalSpan"],"originalText":literal,
                "basis":"literal lexical coverage in actual delivered text, not semantic success"}));}
        }
    }
    let audit=if contract.is_object(){super::objective_audit::review_contract(&json!({"originalObjective":original,"originalSha256":sha(original),
        "candidateOriginalObjective":original,"candidateTrace":traces,"producerClaimsObjectiveComplete":false}),contract,c)?}else{Value::Null};
    let replay=reviewed_replay(q,observation)?;let(replay_tokens,reproduced)=replay_gates(replay);let deficiency=unified_deficiency(q,observation)?;
    let nodes=source_nodes(q,c)?;let edges=call_graph(&nodes);
    let diagnosis=source_diagnosis(&nodes,&edges,body,original,correction,replay,c)?;
    let mut by_root:BTreeMap<String,Vec<Value>>=BTreeMap::new();
    for row in &diagnosis{let r=st(&row["component"],"sourceRoot")?;by_root.entry(r.to_owned()).or_default().push(row.clone());}
    let mut repair_goals=Vec::new();
    for(root,components)in by_root{
        let mut suggested=json!({"sourceRoot":root,"candidateAffectedNativeComponents":components,"originalFailureObservationDigest":observation["digest"],
            "repairObjective":format!("Investigate the actual retained ordinary cognition limitation or failure, identify its underlying source mechanism and derive any supported repair. Preserve the originally requested behavior: {original}. {} {}",
                if correction.is_empty(){"Use independently authored original behavior evidence before modifying any source.".to_owned()}else{format!("Account for the owner's selected correction: {correction}.")},
                if replay_tokens.is_empty(){String::new()}else{format!("Trace the actually observed isolated native gates {} against the original source declarations and independent expected behavior; distinguish observed replay boundary from inferred causal defect.",replay_tokens.iter().cloned().collect::<Vec<_>>().join(", "))}),
            "independentOriginalReplayObligations":[{"originalObjectiveSha256":sha(original),"actualOriginalDeliveredOutputSha256":sha(actual),
                "sourceObligationContract":contract,"requiresReproduceBaselineFailure":true,"mustNotTreatOriginalAnswerAsExpectedBehavior":true},
                {"originalCorrectionSha256":if correction.is_empty(){Value::Null}else{json!(sha(correction))},
                "requiresSeparatelyAuthoredBehaviorCases":true,"mustPreserveUnaffectedOriginalBehaviors":true},
                {"actualIsolatedReplayBoundaryEvidenceDigest":replay.map(|r|&r["digest"]),"actualOriginalReplyBytesReproducedInSelectedPrefixAndTurn":reproduced,"originalExpectedOutcomeStillIndependent":true,"mustReproduceActualGateOrExplainChangedRuntimeBeforeAttributingRepair":true}],
            "requiresActualSourceDiagnosisBeforeChange":true,"requiresActualWholeWorkflowRegressionBeforeActivation":true,
            "productionKernelActivationAuthorized":false,"externalEffectsAuthorized":false});
        suggested["repairProposalDigest"]=json!(sha(&suggested.to_string()));repair_goals.push(suggested);
    }
    let mut typed_acquisition=Vec::new();
    if let Some(record)=deficiency{
        let symbols=deficiency_symbols(record);let mut matched=BTreeMap::<String,Vec<Value>>::new();
        for n in &nodes{let exact=symbols.intersection(&n.literals).cloned().chain(symbols.iter().filter(|p|n.name==**p||n.qualified.ends_with(&format!("::{p}"))).cloned()).collect::<BTreeSet<_>>();if exact.is_empty(){continue;}
            let associated=diagnosis.iter().find(|row|row["component"]["declarationDigest"]==n.key);
            // Exact source occurrence alone is not causal evidence. Only a
            // declaration in the existing original failure/replay diagnosis
            // can become an isolated source repair candidate.
            if let Some(d)=associated{let mut role=d.clone();role["actualExactTypedDeficiencySymbols"]=json!(exact);matched.entry(n.root.clone()).or_default().push(role);}
        }
        for r in record["body"]["actualUnfulfilledTypedRoles"].as_array().into_iter().flatten(){let missing=r["missingAcquiredProducer"]==true;typed_acquisition.push(json!({"actualUnfulfilledTypedRole":r["unfulfilledObjectiveRole"],"actualCandidateProducerPrerequisites":r["candidateProducers"],"requiredObservationOrCompetenceOutcomeShape":r["requiredObservationOrCompetenceOutcomeShape"],"nextAcquisitionKind":if missing{"acquire-or-synthesize-missing-typed-transition-producer"}else{"resolve-missing-original-observation-or-binding-before-repair"},"actualOriginalDeficiencyDigest":record["digest"],"freshOriginalSourceAndIndependentOutcomeRequired":true,"hypotheticalStateIsObservation":false,"externalEffectsAuthorized":false}));}
        for(root,mut components)in matched{components.sort_by(|a,b|b["rank"].as_u64().cmp(&a["rank"].as_u64()));components.truncate(12);let missing=record["body"]["actualUnfulfilledTypedRoles"].as_array().into_iter().flatten().filter(|r|r["missingAcquiredProducer"]==true).map(|r|r["unfulfilledObjectiveRole"].to_string()).collect::<Vec<_>>();if missing.is_empty()||!reproduced{continue;}
            let repair=format!("Repair the source mechanism underlying the independently retained ordinary cognition deficiency, not the hypothetical state. The original objective was {original}. Preserve the actual observed source constraints and independently authored behavior. Derive a reusable typed mechanism for the following actual unfulfilled relational roles and missing producers: {}. Reconcile any unresolved prerequisites using original sources; compare an isolated candidate to the unchanged incumbent without copying held outcomes.",missing.join("; "));
            let mut candidate=json!({"sourceRoot":root,"candidateAffectedNativeComponents":components,"originalFailureObservationDigest":observation["digest"],"actualUnifiedExperienceDeficiencyDigest":record["digest"],"repairObjective":repair,"independentOriginalReplayObligations":typed_acquisition,"requiresActualSourceDiagnosisBeforeChange":true,"requiresActualWholeWorkflowRegressionBeforeActivation":true,"productionKernelActivationAuthorized":false,"externalEffectsAuthorized":false});
            candidate["repairProposalDigest"]=json!(sha(&candidate.to_string()));repair_goals.push(candidate);
        }
    }
    let convergences=cognition_failure_convergence::converge(q,observation,&nodes,&edges,c)?;
    for witness in &convergences{let b=&witness["body"];let component=&b["sharedOriginalSourceDeclaration"];let root=st(component,"sourceRoot")?;let cases=b["actualIndependentFailureWitnesses"].as_array().ok_or("E_SCOPE: exact independent original failures")?;
        let behavior=cases.iter().map(|w|format!("Original objective: {}. Selected original correction: {}.",w["originalObjective"].as_str().unwrap_or(""),w["selectedOriginalCorrection"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("\n");
        let objective=format!("Independently diagnose and repair the shared native mechanism in {} at {} which is reached by distinct reproduced retained failures. Derive a reusable typed representation or algorithm that preserves all original obligations across their domains, not request-specific responses. Compare an isolated candidate to the unchanged incumbent on independently authored native behavior. Original construction evidence:\n{}",component["originalFilePath"].as_str().unwrap_or(""),component["originalSymbol"].as_str().unwrap_or(""),behavior);
        let mut candidate=json!({"sourceRoot":root,"candidateAffectedNativeComponents":[{"component":component,"rank":b["minimumSourceRelevanceRank"],"actualRuntimeDefectEstablished":false}],"originalFailureObservationDigest":observation["digest"],"crossDomainFailureConvergenceDigest":witness["digest"],"repairObjective":objective,"independentOriginalReplayObligations":cases.iter().map(|w|json!({"originalFailureDigest":w["failureDigest"],"actualOriginalReplayBoundaryEvidenceDigest":w["actualReplayBoundaryEvidenceDigest"],"sourceObligationContract":w["originalSourceObligationContract"],"requiresSeparateAuthoredBehaviorCases":true,"requiresUnchangedIncumbentComparison":true,"constructionCasesExcludedFromIndependentOracle":true})).collect::<Vec<_>>(),"requiresActualSourceDiagnosisBeforeChange":true,"requiresActualWholeWorkflowRegressionBeforeActivation":true,"productionKernelActivationAuthorized":false,"externalEffectsAuthorized":false});
        candidate["repairProposalDigest"]=json!(sha(&candidate.to_string()));repair_goals.push(candidate);
    }
    let mut result=json!({"schema":"asterion.control.ordinary-cognition-failure-evolution-agenda/1","originalObjective":original,
        "failureObservationDigest":observation["digest"],"originalSourceObligationContract":contract,"actualDeliveredLiteralCoverageReview":audit,
        "selectedCorrectionMeaning":correction_semantics,"actualIsolatedReplayBoundaryEvidence":replay,"actualSelectedOriginalReplyBytesReproducedInReplay":reproduced,"actualReplayNativeGateLiterals":replay_tokens,"sourceDiagnosisCandidates":diagnosis,"actualSourceCallEdgeCount":edges.len(),"actualInspectedNativeDeclarations":nodes.len(),
        "sourceInspectionIsRelevanceBoundedAndNotWholeRepositoryClosure":true,
        "candidateCrossComponentRepairObjectives":repair_goals,"actualBaselineFailureReproduced":false,
        "independentOriginalOutcomeEvidenceStillRequired":true,"productionKernelActivationAuthorized":false,"externalEffectsAuthorized":false});
    if !convergences.is_empty(){result["actualCrossDomainFailureConvergences"]=json!(convergences);}
    if let Some(record)=deficiency{result["actualUnifiedExperienceDeficiencyDigest"]=record["digest"].clone();result["actualUnifiedExperienceAcquisitionNeeds"]=json!(typed_acquisition);}
    Ok(json!({"state":"review-source-bound-ordinary-cognition-evolution-agenda","body":result,"digest":sha(&result.to_string()),"externalEffectsAuthorized":false}))
}
pub(super) fn capture(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let b=&q["failureBody"];
    let original=st(b,"originalObjective")?;
    let actual=b["actualDeliveredText"].as_str().ok_or("E_TYPE: actual original reply")?;
    let correction=b["selectedOriginalCorrection"].as_str().ok_or("E_TYPE: selected original correction")?;
    if b["schema"]!="asterion.control.retained-cognition-failure-observation/1"||b["hostOriginalConversationRevalidated"]!=true||
        b["externalEffectsAuthorized"]!=false||b["newRetentionAuthorityGranted"]!=false||
        b["originalObjectiveSha256"]!=sha(original)||b["actualDeliveredTextSha256"]!=sha(actual)||b["correctionSha256"]!=sha(correction)||
        original.len()>8192||actual.len()>16384||correction.len()>8192{return Err("E_SCOPE: exact retained original failure bytes required".into());}
    for k in ["project","conversation","originalRequestId","actualReplyId","actualReplyState"]{st(b,k)?;}
    if b["actualReplyState"]!="failed"&&!(b["actualReplyState"]=="unresolved"&&b["actualObjectiveIncompletenessObserved"]==true)&&correction.is_empty()&&b["actualWorkResultPin"].as_str().is_none(){
        return Err("E_SCOPE: actual retained failure or selected correction required".into());
    }
    Ok(json!({"body":b,"digest":sha(&b.to_string()),"externalEffectsAuthorized":false}))
}
/// Reproduce the selected original conversation through the actual native
/// interactive executor in a fresh isolated context. Replaying a selected
/// prefix reconstructs its state; no original historical context is claimed.
/// Never invoke pending action plans, connector calls or durable publication.
pub(super) fn replay(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let failure=&q["failureObservation"];let body=&failure["body"];
    if failure["digest"]!=sha(&body.to_string())||body["schema"]!="asterion.control.retained-cognition-failure-observation/1"||
        body["hostOriginalConversationRevalidated"]!=true||body["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: exact retained original conversation replay".into());}
    let mut turns=Vec::new();
    if let Some(prefix)=body["selectedReplayPrefix"].as_array(){
        if prefix.len()>8{return Err("E_RESOURCE: original cognition replay prefix extent".into());}
        for turn in prefix{
            let text=st(turn,"text")?;
            if text.len()>8192||sha(text)!=st(turn,"textSha256")?{return Err("E_INTEGRITY: original selected replay prefix changed".into());}
            turns.push(json!({"text":text,"originalRequestId":turn["originalRequestId"],"actualReplyId":turn["actualReplyId"],
                "originalReplySha256":turn["originalReplySha256"]}));
        }
    }
    turns.push(json!({"text":st(body,"originalObjective")?,"originalRequestId":body["originalRequestId"],
        "actualReplyId":body["actualReplyId"],"originalReplySha256":body["actualDeliveredTextSha256"]}));
    let mut state=if q["replayCheckpoint"].is_null(){
        json!({"schema":"asterion.control.isolated-cognition-failure-replay/1","originalFailureDigest":failure["digest"],
            "turnDigest":sha(&json!(turns).to_string()),"exactReplayKernelSourcePin":q["exactReplayKernelSourcePin"],"replayLanguageMode":"auto","registeredOrdinaryUtteranceIdentities":true,"at":0,"child":null,"context":null,"receipts":[]})
    }else{
        let cp=&q["replayCheckpoint"];if cp["digest"]!=sha(&cp["body"].to_string()){return Err("E_INTEGRITY: original cognition replay cursor changed".into());}
        cp["body"].clone()
    };
    if state["originalFailureDigest"]!=failure["digest"]||state["turnDigest"]!=sha(&json!(turns).to_string())||state["exactReplayKernelSourcePin"]!=q["exactReplayKernelSourcePin"]{
        return Err("E_SCOPE: original retained cognition failure replay input changed".into());
    }
    let at=state["at"].as_u64().ok_or("E_TYPE: cognition replay turn")? as usize;
    if at>turns.len()||state["receipts"].as_array().is_none_or(|r|r.len()!=at){return Err("E_INTEGRITY: cognition replay cursor turn boundary".into());}
    if at==turns.len(){
        let receipts=state["receipts"].as_array().unwrap();let last=receipts.last().ok_or("E_EVIDENCE: original failed turn not replayed")?;
        let prefix_match=receipts[..receipts.len()-1].iter().all(|r|r["actualReplyBytesReproduced"]==true);
        return Ok(json!({"state":"isolated-original-cognition-failure-replay-completed","originalFailureDigest":failure["digest"],
            "actualNativeTurnReceipts":receipts,"actualReplayBoundaryEvidence":compact_replay_witness(failure,&state)?,"selectedPrefixRepliesReproduced":prefix_match,
            "originalFailedReplyBytesReproduced":last["actualReplyBytesReproduced"],
            "originalNativeFailurePhase":last["actualNativePhase"],"actualNativeMeaning":last["actualNativeMeaning"],
            "historicalContextIdentityEstablished":false,"historicalSpeechLocaleReconstructed":false,"actualReplayLanguageAdmission":state["replayLanguageMode"].as_str().unwrap_or("original-legacy-default"),"actualRegisteredOrdinaryUtteranceIdentitiesUsed":state["registeredOrdinaryUtteranceIdentities"]==true,"actualOriginalFailureCauseEstablished":false,
            "requiresIndependentExpectedOutcome":true,"newRetentionAuthorityGranted":false,"externalEffectsAuthorized":false}));
    }
    let turn=&turns[at];let text=st(turn,"text")?;
    let basis=format!("isolated-failure-replay:{}:{at}",st(failure,"digest")?);
    let source=if state["registeredOrdinaryUtteranceIdentities"]==true{format!("utterance:{}",sha(&basis))}else{basis};
    let mut request=json!({"operation":"cognition.interact","sourceId":source,"objectiveId":format!("{source}:objective"),
        "requestId":format!("replay-{at}"),"grant":q["grant"]});
    if state["replayLanguageMode"]=="auto"{request["language"]=json!("auto");}
    if state["child"].is_null(){
        request["text"]=json!(text);request["objectiveAnalysisAuthorized"]=json!(true);
        if !state["context"].is_null(){for key in ["knowledge","nativeLearning","selfModel","discourse"]{
            if let Some(v)=state["context"].get(key){request[key]=v.clone();}
        }}
    }else{request["checkpoint"]=state["child"].clone();}
    let actual=super::workspace::execute_cancelable(&request,c)?;
    if actual["state"]=="suspended"{
        state["child"]=actual["checkpoint"].clone();
    }else{
        let answer=actual["answer"].as_str().unwrap_or("");
        let matches=sha(answer)==st(turn,"originalReplySha256")?;
        let ret=json!({"originalRequestId":turn["originalRequestId"],"actualReplyId":turn["actualReplyId"],
            "originalReplySha256":turn["originalReplySha256"],"actualReplayReplySha256":sha(answer),
            "actualReplyBytesReproduced":matches,"actualNativePhase":actual["phase"],"actualNativeState":actual["state"],
            "actualNativeMeaning":actual["meaning"],"actualNativeAnswerStatus":actual["answers"]["status"],
            "actualNativeBlocker":actual["blocker"],"actualReplayReply":answer,"worldEffectsExecuted":false});
        if actual["state"]=="awaiting-action"||actual["phase"]=="awaiting-action"{
            return Ok(json!({"state":"isolated-cognition-replay-reached-external-action-boundary","actualNativeTurn":ret,
                "pendingExternalActionNotExecuted":true,"newRetentionAuthorityGranted":false,"externalEffectsAuthorized":false}));
        }
        state["receipts"].as_array_mut().unwrap().push(ret);state["at"]=json!(at+1);
        state["context"]=actual["context"].clone();state["child"]=Value::Null;
    }
    Ok(json!({"state":"suspended","replayCheckpoint":{"body":state,"digest":sha(&state.to_string())},
        "completedOriginalReplayTurns":state["at"],"newRetentionAuthorityGranted":false,"externalEffectsAuthorized":false}))
}
