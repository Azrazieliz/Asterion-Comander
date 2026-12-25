//! Lower original recursive source to an executable portfolio of direct and
//! demand-cached evaluation strategies. Neither algorithm is fitted to the
//! name, results or input domain of the original application.
use super::{digest,resident_bytes};
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};
fn calls(v:&Value,out:&mut BTreeSet<String>){
    match v{
        Value::Array(a)=>for x in a{calls(x,out);},
        Value::Object(o)=>{
            if v["op"]=="const"{return;}
            if v["op"]=="call"{if let Some(s)=v["name"].as_str(){out.insert(s.into());}}
            for x in o.values(){calls(x,out);}
        },_=>{}
    }
}
fn reaches(g:&BTreeMap<String,BTreeSet<String>>,start:&str)->BTreeSet<String>{
    let mut reached=BTreeSet::new();let mut stack=g.get(start).into_iter().flatten().cloned().collect::<Vec<_>>();
    while let Some(k)=stack.pop(){if reached.insert(k.clone()){stack.extend(g.get(&k).into_iter().flatten().cloned());}}
    reached
}
pub(super) fn lower(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let p=&q["program"];super::validate_owned_execution(p)?;
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20).min(256<<20);
    if resident_bytes(p)?>memory/8{return Err("E_RESOURCE: original source size".into());}
    let fs=p["functions"].as_object().filter(|x|!x.is_empty()&&x.len()<=256).ok_or("E_SOURCE: bounded original callable set")?;
    let pin=digest("control.target-source-program",p)?;
    if q.get("programDigest").is_some_and(|x|x!=&json!(pin)){return Err("E_INTEGRITY: original owned callable source identity".into());}
    let mut graph=BTreeMap::new();for(name,f)in fs{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original callable analysis".into());}
        let mut edges=BTreeSet::new();calls(&f["body"],&mut edges);graph.insert(name.clone(),edges);
    }
    let mut roots=BTreeSet::new();calls(&p["body"],&mut roots);let mut reachable=roots.clone();for r in roots{reachable.extend(reaches(&graph,&r));}
    let mut selected=vec![];let mut rebind=String::new();
    for (ordinal,name) in fs.keys().enumerate(){
        if reachable.contains(name)&&reaches(&graph,name).contains(name){
            selected.push(json!({"originalSymbol":name,"ordinal":ordinal,"mutuallyReachable":reaches(&graph,name).into_iter().filter(|n|reaches(&graph,n).contains(name)).collect::<Vec<_>>()}));
            // The owned JS lowerer specifies and emits mechanism{ordinal} from
            // this same ordered symbol map. Rebind declarations in one fresh
            // lexical session. Never rewrite user literals, identifiers or ASTs.
            rebind.push_str(&format!("const raw{ordinal}=mechanism{ordinal};mechanism{ordinal}=function(context,...argv){{if(context!==sourceInput)throw new Error('E_SOURCE_CONTEXT');return demand.invoke({ordinal},argv,()=>raw{ordinal}(context,...argv));}};\n"));
        }
    }
    if selected.is_empty(){return Err("E_UNRESOLVED: original source has no reachable recursive component".into());}
    let base=super::mechanism_javascript::compile_exact_i64_script(p)?;
    let source=format!("{}\nfunction originalSession(sourceInput,demand){{\n{base}\n{rebind}\nreturn solve(sourceInput);\n}}\n",include_str!("demand_cache_runtime.js"));
    let sha=asterion_store::persistence::hash(source.as_bytes());
    let r=json!({"schema":"asterion.control.recursive-host-portfolio/1","originalProgramDigest":pin,"state":"source-proposed","selectedRecursiveCallables":selected,"generatedFiles":[{"path":"source_portfolio.mjs","sha256":sha,"source":source}],"provenance":{"originalAlgorithmAndCallableNamesExternallySupplied":true,"originalMemoizationOrCacheLayoutSupplied":false,"exactInputScopedCacheAndControlRecursionBoundDerived":true,"genericTargetRuntimeManuallyDeveloped":true,"selectionRequiresActualIndependentSourceInputs":true,"selectionUsesActualFunctionBodyWorkNotWallClockEstimate":true,"actualTargetRuntimeExecutedByConstruction":false},"externalEffectsAuthorized":false,"unboundedEquivalenceClaimed":false});
    if resident_bytes(&r)?>memory {return Err("E_RESOURCE: emitted source extent".into());}Ok(r)
}
