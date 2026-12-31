//! Cognition failure discovery from exact retained ordinary execution and
//! original user correction. Trace the actual source obligation contract,
//! inspect authorized repository declarations and call edges, formulate
//! source-bound cross-component repair objectives and independent replay
//! obligations. Static relevance is not proof of a defect.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,BinaryHeap};
use std::cmp::Reverse;
use std::sync::atomic::{AtomicBool,Ordering};
use syn::{visit::{self,Visit},ExprCall,ExprMethodCall,LitStr,Item,ItemFn,ImplItem};
type R<T>=Result<T,String>;
#[path="cognition_failure_convergence.rs"] mod cognition_failure_convergence;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
/// Hash the exact existing JSON serialization without allocating a second
/// full string of a long retained conversation or replay checkpoint.
fn json_sha(v:&Value)->R<String>{
 use sha2::{Digest,Sha256};use std::io::Write;
 struct Sink(Sha256);impl Write for Sink{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
 let mut sink=Sink(Sha256::new());serde_json::to_writer(&mut sink,v).map_err(|e|e.to_string())?;Ok(format!("{:x}",sink.0.finalize()))
}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: cognition failure observation {k}"))}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: original cognition failure diagnosis".into())}else{Ok(())}}
fn words(s:&str)->BTreeSet<String>{let mut a=String::new();let mut lower=false;for c in s.chars(){if lower&&c.is_uppercase(){a.push(' ');}a.push(if c.is_alphanumeric(){c.to_lowercase().next().unwrap_or(c)}else{' '});lower=c.is_lowercase();}a.split_whitespace().filter(|w|w.len()>2&&!matches!(*w,"the"|"and"|"for"|"with"|"that"|"from"|"this"|"was"|"has"|"are")).map(str::to_owned).collect()}
fn objective(text:&str,memory:u64,c:&AtomicBool)->R<Value>{
    // Original multilingual failure and correction scopes use their actual
    // qualified local structure, not the English grammar as a surrogate.
    let observed=match control_language_structure::language_id_runtime::identify(text,memory/4){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>Value::Null,Err(e)=>return Err(e)};
    if let Some(language)=observed["language"].as_str().filter(|v|matches!(*v,"fr"|"de"|"ja")&&observed["relativeSourceEvidenceQualified"]==true&&observed["sourceEvidenceQualified"]==true){
        if let Some(pack)=control_language_structure::multilingual_pack::get(language,memory/2)?{
            let boundary=control_language_structure::embedded_boundary::model(memory/4).ok();
            let mut result=control_language_structure::objective::formulate_document(&pack.model,None,boundary,text,&[],memory/2,c)?;
            result["actualOriginalSourceLanguage"]=json!(language);result["actualForeignSourceNotEnglishSubstitution"]=json!(true);return Ok(result);
        }
    }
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
    fn visit_lit_str(&mut self,n:&'ast LitStr){let x=n.value();self.literals.insert(x);}
}
#[derive(Clone)]
struct Node{key:String,root:String,path:String,manifest:String,file_sha:String,name:String,qualified:String,calls:BTreeSet<String>,literals:BTreeSet<String>,language:String,indexed_symbol:Option<String>,exact_indexed_targets:BTreeSet<String>,span:Option<[u64;2]>}
fn append_fn(out:&mut Vec<Node>,root:&str,manifest:&str,path:&str,file_sha:&str,prefix:&str,name:&str,body:&syn::Block,c:&AtomicBool)->R<()>{
    stop(c)?;let mut scan=Calls::default();scan.visit_block(body);
    let qualified=if prefix.is_empty(){name.into()}else{format!("{prefix}::{name}")};
    let key=sha(&json!([root,path,qualified,file_sha]).to_string());
    out.push(Node{key,root:root.into(),path:path.into(),manifest:manifest.into(),file_sha:file_sha.into(),name:name.into(),qualified,calls:scan.calls,literals:scan.literals,language:"rust".into(),indexed_symbol:None,exact_indexed_targets:BTreeSet::new(),span:None});
    Ok(())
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
fn source_language(path:&str)->Option<&'static str>{
    match path.rsplit('.').next()?{"rs"=>Some("rust"),"java"=>Some("java"),"kt"|"kts"=>Some("kotlin"),
        "py"=>Some("python"),"js"|"mjs"=>Some("javascript"),"ts"|"tsx"=>Some("typescript"),
        "c"|"h"=>Some("c"),"cpp"|"cc"|"hpp"=>Some("cpp"),"cs"=>Some("csharp"),_=>None}
}
/// Original quoted source occurrences are only static relevance evidence.
/// A lexical scan never converts their presence to actual runtime reachability.
fn quoted_source_terms(text:&str,c:&AtomicBool)->R<BTreeSet<String>>{
    let mut result=BTreeSet::new();let mut chars=text.chars().peekable();
    while let Some(ch)=chars.next(){
        stop(c)?;
        if ch=='/'&&chars.peek()==Some(&'/'){while chars.next().is_some_and(|v|v!='\n'){}continue;}
        if ch=='/'&&chars.peek()==Some(&'*'){chars.next();let mut prev=' ';for v in chars.by_ref(){if prev=='*'&&v=='/'{break;}prev=v;}continue;}
        if ch!='"'{continue;}
        let mut raw=String::new();let mut escape=false;let mut closed=false;
        for v in chars.by_ref(){
            if escape{raw.push('\\');raw.push(v);escape=false;continue;}
            if v=='\\'{escape=true;continue;}
            if v=='"'{closed=true;break;}
            raw.push(v);
        }
        if closed&&!raw.is_empty(){result.insert(raw);}
    }Ok(result)
}
fn indexed_declarations(root:&str,manifest:&str,path:&str,source:&str,language:&str,memory:u64,c:&AtomicBool)->R<Vec<Node>>{
    let result=crate::reasoning::execute_cancelable(&json!({"operation":"reasoning.analyze_source","files":[{"path":path,"source":source,"language":language,"revision":manifest}],"memory_bytes":memory}),c)?;
    let file=&result["files"][0];let file_sha=sha(source);
    if file["path"]!=path||file["source_sha256"]!=file_sha{return Err("E_INTEGRITY: original native source index bytes changed".into());}
    let rows=file["symbols"].as_array().ok_or("E_SOURCE: native source declaration index")?;
    let ids=rows.iter().filter_map(|r|r["id"].as_str().map(|id|(id,r))).collect::<BTreeMap<_,_>>();
    let mut calls=BTreeMap::<String,Vec<&Value>>::new();
    for row in result["calls"].as_array().into_iter().flatten(){
        if let Some(caller)=row["caller"].as_str(){calls.entry(caller.into()).or_default().push(row);}
    }
    let mut nodes=Vec::new();
    for row in rows{
        stop(c)?;
        if row["kind"]!="function"||row["has_body"]!=true{continue;}
        let(Some(id),Some(name),Some(start),Some(end))=(row["id"].as_str(),row["name"].as_str(),row["byte_start"].as_u64(),row["byte_end"].as_u64())else{continue;};
        let a=usize::try_from(start).map_err(|_|"E_RESOURCE: source span")?;let b=usize::try_from(end).map_err(|_|"E_RESOURCE: source span")?;let raw=source.get(a..b).ok_or("E_INTEGRITY: native declaration span")?;
        let mut segments=vec![name.to_owned()];let mut parent=row["parent"].as_str();let mut seen=BTreeSet::new();
        while let Some(p)=parent{if !seen.insert(p){return Err("E_INTEGRITY: cyclic original declaration ownership".into());}
            let Some(owner)=ids.get(p)else{break;};if let Some(n)=owner["name"].as_str(){segments.push(n.into());}parent=owner["parent"].as_str();}
        segments.reverse();
        let qualified=if let Some(owner)=row["javaOwner"].as_str(){format!("{}::{}",owner.replace('.', "::"),name)}else{format!("{}::{}",path.rsplit_once('.').map_or(path,|(p,_)|p).replace('/',"::"),segments.join("::"))};
        let mut invocations=BTreeSet::new();let mut exact_targets=BTreeSet::new();
        for call in calls.get(id).into_iter().flatten(){
            let Some(target)=call["target"].as_str()else{continue;};
            if ids.contains_key(target)&&call["resolution"].as_str().is_some_and(|v|v!="unresolved"){exact_targets.insert(target.into());continue;}
            let method=call["method"].as_str().unwrap_or(target);
            if let Some(qualifier)=call["qualifier"].as_str().filter(|v|!v.is_empty()){
                invocations.insert(format!("{}::{}",qualifier.replace('.', "::"),method));
            }else{invocations.insert(method.into());}
        }
        let literals=quoted_source_terms(raw,c)?;
        let key=sha(&json!([root,path,qualified,file_sha,id,start,end]).to_string());
        nodes.push(Node{key,root:root.into(),path:path.into(),manifest:manifest.into(),file_sha:file_sha.clone(),
            name:name.into(),qualified,calls:invocations,literals,language:language.into(),indexed_symbol:Some(id.into()),exact_indexed_targets:exact_targets,span:Some([start,end])});
    }
    Ok(nodes)
}
fn node_extent(n:&Node)->u64{
    (n.key.len()+n.root.len()+n.path.len()+n.manifest.len()+n.file_sha.len()+n.name.len()+n.qualified.len()+n.language.len())as u64*3+
        n.calls.iter().chain(&n.literals).chain(&n.exact_indexed_targets).map(|v|v.len()as u64*3+120).sum::<u64>()+512
}
fn source_nodes(q:&Value,c:&AtomicBool)->R<(Vec<Node>,Value)>{
    let mut out=Vec::new();let mut roots=BTreeSet::new();let mut deferred=Vec::new();let mut unresolved=Vec::new();let mut inspected=0usize;let mut eligible=0usize;
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    let admitted_input=super::engineering::resident_bytes(q)?.saturating_mul(2);
    let available=memory.saturating_sub(admitted_input);
    let retained_budget=available/3;let mut retained=0u64;
    let failure=&q["failureObservation"]["body"];
    let mut terms=words(&format!("{} {}",failure["originalObjective"],failure["selectedOriginalCorrection"]));
    let typed_symbols=deficiency_symbols(&q["actualUnifiedExperienceDeficiency"]);
    let mut routes=BTreeSet::new();if let Some(r)=failure["actualWorkOperation"].as_str(){routes.insert(r.to_owned());}
    // Actual reproduced boundary gates guide source admission before keyword
    // ranking. Relevant Android/JVM and native source can meet in the same
    // graph; no fixed top-file count permanently hides the other components.
    let mut gates=replay_gates(reviewed_replay(q,&q["failureObservation"])?).0;
    for row in q["additionalOriginalFailureObservations"].as_array().into_iter().flatten(){
        let b=&row["failureObservation"]["body"];terms.extend(words(&format!("{} {}",b["originalObjective"],b["selectedOriginalCorrection"])));
        if let Some(r)=b["actualWorkOperation"].as_str(){routes.insert(r.to_owned());}
        if q["hostAllSelectedOriginalFailureScopesRevalidated"]==true&&row["actualReplayBoundaryEvidence"].is_object(){
            let checked=json!({"actualReplayBoundaryEvidence":row["actualReplayBoundaryEvidence"],"actualReplayKernelSourcePin":q["actualReplayKernelSourcePin"],"hostOriginalReplayScopeRevalidated":q["hostOriginalReplayScopeRevalidated"]});
            gates.extend(replay_gates(reviewed_replay(&checked,&row["failureObservation"])?).0);
        }
    }
    // Rank globally across independently reviewed repositories, not each
    // arbitrary first 96 files. Exact full manifest identity is established
    // from original bytes before any language parser is invoked.
    let mut ranked=Vec::<(usize,&str,String,&str,&str,&str)>::new();
    for row in q["reviewedSourceRepositories"].as_array().into_iter().flatten(){
        stop(c)?;let root=st(row,"sourceRoot")?;
        if !roots.insert(root){return Err("E_SCOPE: duplicate selected original cognition repository".into());}
        let files=row["snapshot"]["files"].as_array().ok_or("E_SCOPE: exact selected source repository snapshot required")?;
        let mut hashes=BTreeMap::new();
        for f in files{
            stop(c)?;let path=st(f,"path")?;let source=f["source"].as_str().ok_or("E_SCOPE: original source text")?;let digest=sha(source);
            if f.get("sha256").is_some_and(|p|p!=&json!(digest))||hashes.insert(path,digest).is_some(){return Err("E_INTEGRITY: original native cognition repository source changed".into());}
        }
        let manifest=sha(&json!(hashes).to_string());
        for f in files{
            stop(c)?;let path=st(f,"path")?;let Some(language)=source_language(path)else{continue;};let source=f["source"].as_str().ok_or("E_SCOPE: original source text")?;
            eligible=eligible.saturating_add(1);
            let named=terms.intersection(&words(path)).count();
            let text_terms=terms.iter().filter(|w|source.contains(w.as_str())).count();
            let gate_score=gates.iter().filter(|g|source.contains(format!("\"{g}\"").as_str())).count();
            let score=if routes.iter().any(|r|!r.is_empty()&&source.contains(r.as_str())){10000usize}else{0};
            let score=score.saturating_add(gate_score.saturating_mul(2000)).saturating_add(typed_symbols.iter().filter(|s|source.contains(s.as_str())).count()*500)
                .saturating_add(named*50).saturating_add(text_terms);
            ranked.push((score,root,manifest.clone(),path,source,language));
        }
    }
    ranked.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(b.1)).then(a.3.cmp(b.3)));
    for(_,root,manifest,path,source,language)in ranked{
        stop(c)?;
        let working=available.saturating_sub(retained);
        let parse_need=(source.len()as u64).saturating_mul(64);
        if parse_need>working||retained>=retained_budget{
            deferred.push(json!({"sourceRoot":root,"originalFilePath":path,"actualSourceLanguage":language,"minimumAdditionalSourceAnalysisBytes":parse_need,"reason":"actual-physical-source-graph-grant"}));continue;
        }
        let mut candidate=Vec::new();
        let result=if language=="rust"{
            match syn::parse_file(source){Ok(ast)=>{let module=path.trim_end_matches(".rs").replace('/',"::");
                declarations(&ast.items,root,&manifest,path,&sha(source),&module,&mut candidate,c)},Err(e)=>Err(format!("E_SOURCE: original Rust syntax: {e}"))}
        }else{indexed_declarations(root,&manifest,path,source,language,working,c).map(|nodes|{candidate=nodes;})};
        match result{
            Ok(())=>{},
            Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),
            Err(e)if e.starts_with("E_RESOURCE")=>{deferred.push(json!({"sourceRoot":root,"originalFilePath":path,"actualSourceLanguage":language,"reason":e}));continue;},
            Err(e)if e.starts_with("E_INTEGRITY")=>return Err(e),
            Err(e)=>{unresolved.push(json!({"sourceRoot":root,"originalFilePath":path,"actualSourceLanguage":language,"actualSourceAnalysisGap":e}));continue;}
        }
        let extent=candidate.iter().map(node_extent).sum::<u64>();
        if retained.saturating_add(extent)>retained_budget{
            deferred.push(json!({"sourceRoot":root,"originalFilePath":path,"actualSourceLanguage":language,"minimumAdditionalSourceAnalysisBytes":extent,"reason":"actual-retained-source-declaration-grant"}));continue;
        }
        retained=retained.saturating_add(extent);inspected+=1;out.extend(candidate);
    }
    let report=json!({"actualEligibleOriginalSourceFiles":eligible,"actualInspectedOriginalSourceFiles":inspected,
        "actualOriginalSourceFilesDeferred":deferred,"actualOriginalSourceFilesWithUnresolvedSyntax":unresolved,
        "actualOriginalSourceInventoryComplete":eligible==inspected,"actualRetainedDeclarationExtent":retained,
        "actualOriginalSourceGraphPhysicalGrant":retained_budget,"actualSourceSelectionByReproducedNativeGates":gates,"actualOriginalRuntimeDefectEstablished":false});
    Ok((out,report))
}
fn call_graph(nodes:&[Node])->Vec<(usize,usize,String)>{
    let mut by:BTreeMap<(&str,&str),Vec<usize>>=BTreeMap::new();let mut ids=BTreeMap::new();
    for(i,n)in nodes.iter().enumerate(){by.entry((&n.root,&n.name)).or_default().push(i);if let Some(id)=&n.indexed_symbol{ids.insert((n.root.as_str(),id.as_str()),i);}}
    let mut edges=BTreeSet::new();
    for(i,n)in nodes.iter().enumerate(){
        for id in &n.exact_indexed_targets{
            if let Some(&j)=ids.get(&(n.root.as_str(),id.as_str())){if i!=j{edges.insert((i,j,format!("exact-source-index:{}",nodes[j].qualified)));}}
        }
        for called in &n.calls{
            let suffix=called.rsplit("::").next().unwrap_or(called);
            let Some(matches)=by.get(&(n.root.as_str(),suffix))else{continue;};
            let local=matches.iter().copied().filter(|j|nodes[*j].path==n.path).collect::<Vec<_>>();
            // Match only the same actual repository identity. An unresolved
            // call is a static candidate; unrelated reviewed repositories
            // cannot be silently bridged by a shared short method name.
            let target=if called.contains("::"){
                let candidates=matches.iter().copied().filter(|j|nodes[*j].qualified.ends_with(called)).collect::<Vec<_>>();
                if candidates.len()==1{Some(candidates[0])}else if local.len()==1{Some(local[0])}else{None}
            }else if local.len()==1{Some(local[0])}else if matches.len()==1{Some(matches[0])}else{None};
            if let Some(j)=target.filter(|j|*j!=i){edges.insert((i,j,called.clone()));}
        }
    }edges.into_iter().collect()
}
fn node_ref(n:&Node)->Value{json!({"sourceRoot":n.root,"sourceManifestDigest":n.manifest,"originalFilePath":n.path,
    "originalFileSha256":n.file_sha,"originalSymbol":n.qualified,"declarationDigest":n.key,"actualOriginalSourceLanguage":n.language,
    "actualOriginalIndexedDeclarationSpan":n.span,"actualOriginalIndexedDeclarationIdentity":n.indexed_symbol})}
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
#[derive(Clone)]
struct DiagnosisPath{seed:usize,node:usize,class:u8,score:usize,depth:usize,parent:Option<(usize,usize,bool)>}
/// Propagate exact static route/gate relevance through the indexed source
/// graph. Persistent parent links replace cloned full call paths at each
/// edge; the already admitted graph can reach distant underlying machinery
/// without an artificial three-hop cutoff. Each distinct evidence class
/// retains its strongest actual path; the remainder is explicitly partial.
fn source_diagnosis(nodes:&[Node],edges:&[(usize,usize,String)],observation:&Value,objective:&str,correction:&str,replay:Option<&Value>,memory:u64,work:u64,c:&AtomicBool)->R<(Vec<Value>,Value)>{
    let route=observation["actualWorkOperation"].as_str().unwrap_or("");
    let terms=words(&format!("{objective} {correction}"));let(gates,reproduced)=replay_gates(replay);
    let mut adjacency=vec![Vec::<(usize,usize,bool)>::new();nodes.len()];
    for (i,(a,b,_))in edges.iter().enumerate(){stop(c)?;if *a<nodes.len()&&*b<nodes.len(){adjacency[*a].push((*b,i,true));adjacency[*b].push((*a,i,false));}}
    let mut seeds=Vec::<(usize,usize,u8,bool,BTreeSet<String>)>::new();
    for(i,n)in nodes.iter().enumerate(){
        stop(c)?;
        let route_match=!route.is_empty()&&n.literals.contains(route);
        let role_words=words(&n.qualified);
        let overlap=terms.intersection(&role_words).count();
        let literal_overlap=n.literals.iter().map(|l|terms.intersection(&words(l)).count()).max().unwrap_or(0);
        let gate_matches=gates.intersection(&n.literals).cloned().collect::<BTreeSet<_>>();
        let score=(if route_match{120usize}else{0})+overlap*10+literal_overlap*3+gate_matches.len()*if reproduced{90}else{30};
        if !gate_matches.is_empty(){seeds.push((score,i,0,route_match,gate_matches.clone()));}
        if route_match{seeds.push((score,i,1,true,gate_matches.clone()));}
        if score>0&&overlap+literal_overlap>0{seeds.push((score,i,2,route_match,gate_matches));}
    }
    seeds.sort_by_key(|r|(Reverse(r.0),r.2,r.1));
    let physical=memory/6;let mut spent=0u64;let mut deferred=0usize;
    let base=(nodes.len()as u64).saturating_mul(96).saturating_add((edges.len()as u64).saturating_mul(64));
    let mut arena=Vec::<DiagnosisPath>::new();let mut queue=BinaryHeap::<(usize,Reverse<usize>,usize)>::new();
    let mut best=BTreeMap::<(usize,u8),usize>::new();
    let rank=|p:&DiagnosisPath|(p.score/(p.depth+1)).max(1);
    let add=|p:DiagnosisPath,arena:&mut Vec<DiagnosisPath>,queue:&mut BinaryHeap<(usize,Reverse<usize>,usize)>,best:&mut BTreeMap<(usize,u8),usize>|{
        let key=(p.node,p.class);let score=rank(&p);
        if best.get(&key).is_some_and(|id|rank(&arena[*id])>score||rank(&arena[*id])==score&&arena[*id].depth<=p.depth){return true;}
        if base.saturating_add((arena.len()as u64).saturating_mul(144)).saturating_add((best.len()as u64).saturating_mul(64)).saturating_add(208)>physical{return false;}
        let id=arena.len();let depth=p.depth;arena.push(p);best.insert(key,id);queue.push((score,Reverse(depth),id));true
    };
    for(seed,(score,node,class,_,_))in seeds.iter().enumerate(){
        if !add(DiagnosisPath{seed,node:*node,class:*class,score:*score,depth:0,parent:None},&mut arena,&mut queue,&mut best){deferred+=1;}
    }
    while let Some((_,_,index))=queue.pop(){
        stop(c)?;
        let path=arena[index].clone();if best.get(&(path.node,path.class))!=Some(&index){continue;}
        if spent>=work{deferred=deferred.saturating_add(1+queue.len());break;}
        for &(next,edge,forward) in &adjacency[path.node]{
            stop(c)?;
            if spent>=work{deferred=deferred.saturating_add(1);break;}spent=spent.saturating_add(1);
            // Stronger ranked evidence replaces weaker paths; cycles cannot
            // improve the same evidence class at a greater path depth.
            if !add(DiagnosisPath{seed:path.seed,node:next,class:path.class,score:path.score,depth:path.depth.saturating_add(1),parent:Some((index,edge,forward))},&mut arena,&mut queue,&mut best){deferred+=1;}
        }
    }
    let mut ranked=BTreeMap::<usize,Vec<usize>>::new();
    for((node,_),index)in best{ranked.entry(node).or_default().push(index);}
    let mut ranked=ranked.into_iter().collect::<Vec<_>>();
    ranked.sort_by_key(|(node,paths)|(Reverse(paths.iter().map(|i|rank(&arena[*i])).max().unwrap_or(0)),*node));
    let reached=ranked.len();let mut retained=0u64;let output_budget=memory/10;let mut out=Vec::new();
    for (node,paths) in ranked{
        stop(c)?;
        let max_rank=paths.iter().map(|id|rank(&arena[*id])).max().unwrap_or(0);
        let mut witnesses=Vec::new();
        for path_id in paths{
            let path=&arena[path_id];let (_,seed_index,_,route_match,gate_matches)=&seeds[path.seed];
            let mut cursor=path_id;let mut hops=Vec::new();
            while let Some((previous,edge,forward))=arena[cursor].parent{
                let(a,b,call)=&edges[edge];hops.push(json!({"direction":if forward{"callee"}else{"caller"},"actualCall":call,"from":node_ref(&nodes[*a]),"to":node_ref(&nodes[*b])}));cursor=previous;
                stop(c)?;
            }
            hops.reverse();
            witnesses.push(json!({"seed":node_ref(&nodes[*seed_index]),"exactOriginalWorkOperationLiteralMatched":route_match,
                "actualReplayBoundaryLiteralMatches":gate_matches,"selectedOriginalRepliesReproducedInIsolatedReplay":reproduced,
                "actualReplayEvidenceDigest":replay.map(|r|&r["digest"]),"actualCallPath":hops,"actualStaticEvidenceClass":path.class,
                "actualPathDepth":path.depth,"staticRelevanceOnly":true,"runtimeCallPathEstablished":false}));
        }
        let score=witnesses.iter().map(|r|r["actualPathDepth"].as_u64().unwrap_or(0)).min().unwrap_or(0);
        let row=json!({"component":node_ref(&nodes[node]),"rank":max_rank,"actualShortestRetainedWitnessDepth":score,"relevanceWitnesses":witnesses,
            "actualRuntimeDefectEstablished":false,"requiresOriginalBehaviorReplay":true});
        let extent=super::engineering::resident_bytes(&row)?.saturating_mul(2);
        if retained.saturating_add(extent)>output_budget{deferred+=1;continue;}
        retained=retained.saturating_add(extent);out.push(row);
    }
    let report=json!({"actualOriginalGateOrRoleSeeds":seeds.len(),"actualReachedSourceDeclarations":reached,
        "actualRetainedSourceDiagnosisDeclarations":out.len(),"actualTraversedStaticSourceEdges":spent,
        "actualDeferredSourceProofPaths":deferred,"actualSourceDependencySearchCompleteWithinIndexedSource":deferred==0,
        "actualSourceGraphPathAlternativesNotIndependentlyRuntimeQualified":true,"actualNoFixedSourcePathDepthBoundary":true});
    Ok((out,report))
}
pub(super) fn discover(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let observation=&q["failureObservation"];let body=&observation["body"];
    if observation["digest"]!=json_sha(body)?||body["schema"]!="asterion.control.retained-cognition-failure-observation/1"||
        body["externalEffectsAuthorized"]!=false||body["hostOriginalConversationRevalidated"]!=true{
        return Err("E_SCOPE: exact retained original ordinary cognition failure observation required".into());
    }
    let original=st(body,"originalObjective")?;
    let actual=body["actualDeliveredText"].as_str().unwrap_or("");
    let correction=body["selectedOriginalCorrection"].as_str().unwrap_or("");
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    let extent=super::engineering::resident_bytes(body)?.saturating_mul(4);
    if extent>memory/2{return Err(format!("E_RESOURCE: exact original cognition failure requires {} bytes before source diagnosis",extent.saturating_mul(2)));}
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
    let (nodes,source_inventory)=source_nodes(q,c)?;let edges=call_graph(&nodes);
    let (diagnosis,source_traversal)=source_diagnosis(&nodes,&edges,body,original,correction,replay,memory,q["grant"]["steps"].as_u64().unwrap_or(100000),c)?;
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
        for(root,mut components)in matched{components.sort_by(|a,b|b["rank"].as_u64().cmp(&a["rank"].as_u64()));let missing=record["body"]["actualUnfulfilledTypedRoles"].as_array().into_iter().flatten().filter(|r|r["missingAcquiredProducer"]==true).map(|r|r["unfulfilledObjectiveRole"].to_string()).collect::<Vec<_>>();if missing.is_empty()||!reproduced{continue;}
            let repair=format!("Repair the source mechanism underlying the independently retained ordinary cognition deficiency, not the hypothetical state. The original objective was {original}. Preserve the actual observed source constraints and independently authored behavior. Derive a reusable typed mechanism for the following actual unfulfilled relational roles and missing producers: {}. Reconcile any unresolved prerequisites using original sources; compare an isolated candidate to the unchanged incumbent without copying held outcomes.",missing.join("; "));
            let mut candidate=json!({"sourceRoot":root,"candidateAffectedNativeComponents":components,"originalFailureObservationDigest":observation["digest"],"actualUnifiedExperienceDeficiencyDigest":record["digest"],"repairObjective":repair,"independentOriginalReplayObligations":typed_acquisition,"requiresActualSourceDiagnosisBeforeChange":true,"requiresActualWholeWorkflowRegressionBeforeActivation":true,"productionKernelActivationAuthorized":false,"externalEffectsAuthorized":false});
            candidate["repairProposalDigest"]=json!(sha(&candidate.to_string()));repair_goals.push(candidate);
        }
    }
    let (convergences,convergence_extent)=cognition_failure_convergence::converge(q,observation,&nodes,&edges,c)?;
    for witness in &convergences{let b=&witness["body"];let component=&b["sharedOriginalSourceDeclaration"];let root=st(component,"sourceRoot")?;let cases=b["actualIndependentFailureWitnesses"].as_array().ok_or("E_SCOPE: exact independent original failures")?;
        let behavior=cases.iter().map(|w|format!("Original objective: {}. Selected original correction: {}.",w["originalObjective"].as_str().unwrap_or(""),w["selectedOriginalCorrection"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("\n");
        let objective=format!("Independently diagnose and repair the shared native mechanism in {} at {} which is reached by distinct reproduced retained failures. Derive a reusable typed representation or algorithm that preserves all original obligations across their domains, not request-specific responses. Compare an isolated candidate to the unchanged incumbent on independently authored native behavior. Original construction evidence:\n{}",component["originalFilePath"].as_str().unwrap_or(""),component["originalSymbol"].as_str().unwrap_or(""),behavior);
        let mut candidate=json!({"sourceRoot":root,"candidateAffectedNativeComponents":[{"component":component,"rank":b["minimumSourceRelevanceRank"],"actualRuntimeDefectEstablished":false}],"originalFailureObservationDigest":observation["digest"],"crossDomainFailureConvergenceDigest":witness["digest"],"repairObjective":objective,"independentOriginalReplayObligations":cases.iter().map(|w|json!({"originalFailureDigest":w["failureDigest"],"actualOriginalReplayBoundaryEvidenceDigest":w["actualReplayBoundaryEvidenceDigest"],"sourceObligationContract":w["originalSourceObligationContract"],"requiresSeparateAuthoredBehaviorCases":true,"requiresUnchangedIncumbentComparison":true,"constructionCasesExcludedFromIndependentOracle":true})).collect::<Vec<_>>(),"requiresActualSourceDiagnosisBeforeChange":true,"requiresActualWholeWorkflowRegressionBeforeActivation":true,"productionKernelActivationAuthorized":false,"externalEffectsAuthorized":false});
        candidate["repairProposalDigest"]=json!(sha(&candidate.to_string()));repair_goals.push(candidate);
    }
    let mut result=json!({"schema":"asterion.control.ordinary-cognition-failure-evolution-agenda/1","originalObjective":original,
        "failureObservationDigest":observation["digest"],"originalSourceObligationContract":contract,"actualDeliveredLiteralCoverageReview":audit,
        "selectedCorrectionMeaning":correction_semantics,"actualIsolatedReplayBoundaryEvidence":replay,"actualSelectedOriginalReplyBytesReproducedInReplay":reproduced,"actualReplayNativeGateLiterals":replay_tokens,"sourceDiagnosisCandidates":diagnosis,"actualSourceCallEdgeCount":edges.len(),"actualInspectedNativeDeclarations":nodes.len(),
        "sourceInspectionIsRelevanceBoundedAndNotWholeRepositoryClosure":source_inventory["actualOriginalSourceInventoryComplete"]!=true||source_traversal["actualSourceDependencySearchCompleteWithinIndexedSource"]!=true,
        "actualOriginalSourceInventory":source_inventory,"actualOriginalSourceTraversal":source_traversal,
        "candidateCrossComponentRepairObjectives":repair_goals,"actualBaselineFailureReproduced":false,
        "independentOriginalOutcomeEvidenceStillRequired":true,"productionKernelActivationAuthorized":false,"externalEffectsAuthorized":false});
    result["actualCrossDomainFailureConvergenceSourceExtent"]=convergence_extent;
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
        b["originalObjectiveSha256"]!=sha(original)||b["actualDeliveredTextSha256"]!=sha(actual)||b["correctionSha256"]!=sha(correction){return Err("E_SCOPE: exact retained original failure bytes required".into());}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    let extent=super::engineering::resident_bytes(b)?.saturating_mul(4);
    if extent>memory{return Err(format!("E_RESOURCE: exact retained original failure requires {extent} bytes"));}
    for k in ["project","conversation","originalRequestId","actualReplyId","actualReplyState"]{st(b,k)?;}
    if b["actualReplyState"]!="failed"&&!(b["actualReplyState"]=="unresolved"&&b["actualObjectiveIncompletenessObserved"]==true)&&correction.is_empty()&&b["actualWorkResultPin"].as_str().is_none(){
        return Err("E_SCOPE: actual retained failure or selected correction required".into());
    }
    Ok(json!({"body":b,"digest":json_sha(b)?,"externalEffectsAuthorized":false}))
}
/// Reproduce the selected original conversation through the actual native
/// interactive executor in a fresh isolated context. Replaying a selected
/// prefix reconstructs its state; no original historical context is claimed.
/// Never invoke pending action plans, connector calls or durable publication.
pub(super) fn replay(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let failure=&q["failureObservation"];let body=&failure["body"];
    if failure["digest"]!=json_sha(body)?||body["schema"]!="asterion.control.retained-cognition-failure-observation/1"||
        body["hostOriginalConversationRevalidated"]!=true||body["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: exact retained original conversation replay".into());}
    let prefix=body["selectedReplayPrefix"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let count=prefix.len().checked_add(1).ok_or("E_RESOURCE: original selected replay turn extent")?;
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    let original_extent=super::engineering::resident_bytes(body)?.saturating_mul(3);
    if original_extent>memory/2{return Err(format!("E_RESOURCE: exact selected replay prefix requires {} bytes before cognition",original_extent.saturating_mul(2)));}
    // New replay cursors are bound directly to the whole validated original
    // failure body. Keep older exact cursor digests compatible; no need to
    // re-copy every original utterance as another JSON turn list each time.
    let profile=if q["replayCheckpoint"].is_null(){2}else{q["replayCheckpoint"]["body"]["actualReplayInputProfile"].as_u64().unwrap_or(1)};
    if !matches!(profile,1|2){return Err("E_SCOPE: original cognition replay input profile".into());}
    let final_turn=json!({"text":st(body,"originalObjective")?,"originalRequestId":body["originalRequestId"],"actualReplyId":body["actualReplyId"],"originalReplySha256":body["actualDeliveredTextSha256"]});
    if profile==1||q["replayCheckpoint"].is_null(){for turn in prefix{stop(c)?;let text=st(turn,"text")?;if sha(text)!=st(turn,"textSha256")?{return Err("E_INTEGRITY: original selected replay prefix changed".into());}}}
    let turn_digest=if profile==1{
      let mut legacy=prefix.iter().map(|turn|json!({"text":turn["text"],"originalRequestId":turn["originalRequestId"],"actualReplyId":turn["actualReplyId"],"originalReplySha256":turn["originalReplySha256"]})).collect::<Vec<_>>();legacy.push(final_turn.clone());json_sha(&json!(legacy))?
    }else{sha(&format!("control.exact-selected-original-replay/2:{}:{count}",st(failure,"digest")?))};
    let mut state=if q["replayCheckpoint"].is_null(){
        json!({"schema":"asterion.control.isolated-cognition-failure-replay/1","originalFailureDigest":failure["digest"],"actualReplayInputProfile":2,
            "turnDigest":turn_digest,"exactReplayKernelSourcePin":q["exactReplayKernelSourcePin"],"replayLanguageMode":"auto","registeredOrdinaryUtteranceIdentities":true,"at":0,"child":null,"context":null,"receipts":[]})
    }else{
        let cp=&q["replayCheckpoint"];if cp["digest"]!=json_sha(&cp["body"])?{return Err("E_INTEGRITY: original cognition replay cursor changed".into());}
        cp["body"].clone()
    };
    if state["originalFailureDigest"]!=failure["digest"]||state["turnDigest"]!=turn_digest||state["exactReplayKernelSourcePin"]!=q["exactReplayKernelSourcePin"]{
        return Err("E_SCOPE: original retained cognition failure replay input changed".into());
    }
    let at=state["at"].as_u64().ok_or("E_TYPE: cognition replay turn")? as usize;
    if at>count||state["receipts"].as_array().is_none_or(|r|r.len()!=at){return Err("E_INTEGRITY: cognition replay cursor turn boundary".into());}
    if at==count{
        let receipts=state["receipts"].as_array().unwrap();let last=receipts.last().ok_or("E_EVIDENCE: original failed turn not replayed")?;
        let prefix_match=receipts[..receipts.len()-1].iter().all(|r|r["actualReplyBytesReproduced"]==true);
        return Ok(json!({"state":"isolated-original-cognition-failure-replay-completed","originalFailureDigest":failure["digest"],
            "actualNativeTurnReceipts":receipts,"actualReplayBoundaryEvidence":compact_replay_witness(failure,&state)?,"selectedPrefixRepliesReproduced":prefix_match,
            "originalFailedReplyBytesReproduced":last["actualReplyBytesReproduced"],
            "originalNativeFailurePhase":last["actualNativePhase"],"actualNativeMeaning":last["actualNativeMeaning"],
            "historicalContextIdentityEstablished":false,"historicalSpeechLocaleReconstructed":false,"actualReplayLanguageAdmission":state["replayLanguageMode"].as_str().unwrap_or("original-legacy-default"),"actualRegisteredOrdinaryUtteranceIdentitiesUsed":state["registeredOrdinaryUtteranceIdentities"]==true,"actualOriginalFailureCauseEstablished":false,
            "requiresIndependentExpectedOutcome":true,"newRetentionAuthorityGranted":false,"externalEffectsAuthorized":false}));
    }
    let turn=prefix.get(at).unwrap_or(&final_turn);let text=st(turn,"text")?;if at<prefix.len()&&sha(text)!=st(turn,"textSha256")?{return Err("E_INTEGRITY: original selected replay turn bytes changed".into());}
    let basis=format!("isolated-failure-replay:{}:{at}",st(failure,"digest")?);
    let source=if state["registeredOrdinaryUtteranceIdentities"]==true{format!("utterance:{}",sha(&basis))}else{basis};
    let receipt_extent=super::engineering::resident_bytes(&state["receipts"])?.saturating_mul(3);
    let reserve=original_extent.saturating_add(receipt_extent);
    if reserve>=memory/2{return Err(format!("E_RESOURCE: exact selected replay evidence requires {} bytes before next cognition turn",reserve.saturating_mul(2)));}
    let mut grant=q["grant"].clone();if profile==2{grant["memoryBytes"]=json!(memory-reserve);}
    let mut request=json!({"operation":"cognition.interact","sourceId":source,"objectiveId":format!("{source}:objective"),
        "requestId":format!("replay-{at}"),"grant":grant});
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
    Ok(json!({"state":"suspended","replayCheckpoint":{"body":state,"digest":json_sha(&state)?},
        "completedOriginalReplayTurns":state["at"],"newRetentionAuthorityGranted":false,"externalEffectsAuthorized":false}))
}
