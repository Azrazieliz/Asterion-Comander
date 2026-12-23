//! Recover source-authored behavioral expectations from exact repository
//! syntax. A test assertion is an attributed contract, not an observed pass.
//! No test runner, dynamic module initialization, or host effect is executed.
use super::{digest,required,nonempty,repository,python_source,python_syntax,python_frontend,resident_bytes};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

fn kind(v:&Value)->&str{v["_type"].as_str().unwrap_or("")}
fn name(v:&Value)->Option<&str>{(kind(v)=="Name").then(||v["id"].as_str()).flatten()}
fn literal(v:&Value,locals:&BTreeMap<String,Value>)->Option<Value>{
    match kind(v){
        "Constant" if v.get("value").is_some()&&!v["value"].is_object()&&!v["value"].is_array()=>Some(v["value"].clone()),
        "Name"=>locals.get(name(v)?).cloned(),
        "List"=>Some(Value::Array(v["elts"].as_array()?.iter().map(|row|literal(row,locals)).collect::<Option<_>>()?)),
        "Dict"=>{
            let keys=v["keys"].as_array()?;let values=v["values"].as_array()?;if keys.len()!=values.len(){return None;}
            let mut fields=serde_json::Map::new();for(key,value)in keys.iter().zip(values){
                let key=literal(key,locals)?.as_str()?.to_owned();
                if fields.insert(key,literal(value,locals)?).is_some(){return None;}
            }Some(Value::Object(fields))
        },
        "UnaryOp" if v["op"]["_type"]=="USub"=>literal(&v["operand"],locals)?.as_i64()?.checked_neg().map(|n|json!(n)),
        _=>None,
    }
}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct Route{local:String,member:Option<String>}
fn routes(syntax:&Value,current:&str,path:&str,target_module:&str,target_symbol:&str)->Result<BTreeSet<Route>,String>{
    let mut bindings=BTreeMap::<String,usize>::new();let mut routes=BTreeSet::new();
    let mut declare=|id:&str|{*bindings.entry(id.to_owned()).or_default()+=1;};
    for row in syntax["body"].as_array().ok_or("E_SOURCE: Python original contract module body")?{
        match kind(row){
            "ImportFrom"=>{
                let module=row["module"].as_str().unwrap_or("");let level=row["level"].as_u64().unwrap_or(0);
                let resolved=repository::resolve_module(current,path,module,level).ok();
                for alias in row["names"].as_array().ok_or("E_SOURCE: contract import identities")?{
                    let imported=nonempty(alias,"name")?;if imported=="*"{return Ok(BTreeSet::new());}
                    let local=alias["asname"].as_str().unwrap_or(&imported);declare(local);
                    if resolved.as_deref()==Some(target_module)&&imported==target_symbol{routes.insert(Route{local:local.into(),member:None});}
                }
            },
            "Import"=>{
                for alias in row["names"].as_array().ok_or("E_SOURCE: contract import identities")?{
                    let imported=nonempty(alias,"name")?;
                    let local=alias["asname"].as_str().unwrap_or_else(||imported.split('.').next().unwrap_or(""));
                    declare(local);
                    // Explicit aliases are a precise, directly written call
                    // route. Dotted unaliased namespaces are not guessed.
                    if imported==target_module&&(alias["asname"].is_string()||!imported.contains('.')){
                        routes.insert(Route{local:local.into(),member:Some(target_symbol.into())});
                    }
                }
            },
            "FunctionDef"|"AsyncFunctionDef"=>{
                declare(row["name"].as_str().ok_or("E_SOURCE: contract function name")?);
                if row["decorator_list"].as_array().is_none_or(|v|!v.is_empty()){return Ok(BTreeSet::new());}
            },
            "Assign"=>{
                if literal(&row["value"],&BTreeMap::new()).is_none(){return Ok(BTreeSet::new());}
                for target in row["targets"].as_array().ok_or("E_SOURCE: contract assignment")?{
                    let Some(id)=name(target)else{return Ok(BTreeSet::new());};declare(id);
                }
            },
            "Expr" if kind(&row["value"])=="Constant"=>{},
            // Top-level arbitrary execution or namespace mutation could
            // replace a route. Do not label it as statically owned.
            _=>return Ok(BTreeSet::new()),
        }
    }
    routes.retain(|route|bindings.get(&route.local)==Some(&1));Ok(routes)
}
fn call_route(call:&Value,routes:&BTreeSet<Route>)->bool{
    if kind(call)!="Call"{return false;}
    let func=&call["func"];
    routes.iter().any(|route|match &route.member{
        None=>name(func)==Some(route.local.as_str()),
        Some(member)=>kind(func)=="Attribute"&&name(&func["value"])==Some(route.local.as_str())&&func["attr"]==*member,
    })
}
fn bind_call(call:&Value,binding:&Value,locals:&BTreeMap<String,Value>)->Option<Value>{
    let positional=call["args"].as_array()?.iter().map(|arg|literal(arg,locals)).collect::<Option<Vec<_>>>()?;
    let mut keywords=serde_json::Map::new();
    for keyword in call["keywords"].as_array()?{
        let key=keyword["arg"].as_str()?.to_owned();
        if keywords.insert(key,literal(&keyword["value"],locals)?).is_some(){return None;}
    }
    let bound=python_frontend::arguments(&json!({"binding":binding,"arguments":{"positional":positional,"keywords":keywords}})).ok()?;
    Some(bound["input"].clone())
}
fn span(source:&str,node:&Value)->Option<(usize,usize)>{
    let starts=python_syntax::line_starts(source);
    let at=|line:&Value,column:&Value|->Option<usize>{let line=usize::try_from(line.as_u64()?).ok()?.checked_sub(1)?;starts.get(line)?.checked_add(usize::try_from(column.as_u64()?).ok()?)};
    let start=at(&node["lineno"],&node["col_offset"])?;let end=at(&node["end_lineno"],&node["end_col_offset"])?;
    source.get(start..end)?;Some((start,end))
}
fn python_contracts(source:&str,path:&str,module:&str,entry:&Value,binding:&Value,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
    let syntax=python_syntax::module(source,memory)?;
    let routes=routes(&syntax,module,path,&nonempty(entry,"module")?,&nonempty(entry,"symbol")?)?;
    if routes.is_empty(){return Ok(vec![]);}
    let mut result=Vec::new();let sha=python_source::raw_digest(source);
    for function in syntax["body"].as_array().into_iter().flatten(){
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original contract discovery".into());}
        if kind(function)!="FunctionDef"||function["decorator_list"].as_array().is_none_or(|v|!v.is_empty()){continue;}
        let args=&function["args"];
        if ["posonlyargs","args","kwonlyargs"].iter().any(|k|args[*k].as_array().is_none_or(|v|!v.is_empty()))||
            !args["vararg"].is_null()||!args["kwarg"].is_null(){continue;}
        let Some(body)=function["body"].as_array()else{continue;};
        let mut supported=true;
        for row in body{
            match kind(row){
                "Assert"=>{},
                "Expr" if kind(&row["value"])=="Constant"=>{},
                "Assign" if row["targets"].as_array().is_some_and(|targets|targets.len()==1&&name(&targets[0]).is_some_and(|id|!routes.iter().any(|r|r.local==id)))=>{},
                _=>{supported=false;break;},
            }
        }
        if !supported{continue;}
        let mut locals=BTreeMap::new();let mut cases=Vec::new();
        for row in body{
            if kind(row)=="Assign"{
                let Some(value)=literal(&row["value"],&locals)else{supported=false;break;};
                locals.insert(name(&row["targets"][0]).unwrap().into(),value);continue;
            }
            if kind(row)!="Assert"{continue;}
            let test=&row["test"];
            if kind(test)!="Compare"||test["ops"].as_array().is_none_or(|v|v.len()!=1||v[0]["_type"]!="Eq")||
                test["comparators"].as_array().is_none_or(|v|v.len()!=1){continue;}
            let left=&test["left"];let right=&test["comparators"][0];
            let(call,output)=if call_route(left,&routes){(left,right)}else if call_route(right,&routes){(right,left)}else{continue;};
            if let(Some(input),Some(output),Some((start,end)))=(bind_call(call,binding,&locals),literal(output,&locals),span(source,row)){
                let assertion_sha=python_source::raw_digest(&source[start..end]);
                let id=digest("control.engineering.original-assertion", &json!({"path":path,"sourceSha256":sha,"startByte":start,"endByte":end,"entry":entry,"input":input,"output":output}))?;
                cases.push(json!({"id":id,"sourceRoot":format!("sha256:{sha}"),"sourcePath":path,"sourceSha256":sha,"assertionSha256":assertion_sha,
                    "startByte":start,"endByte":end,"sourceFunction":function["name"],"entry":entry,"input":input,"output":output,
                    "authority":"statically declared exact expected behavior; not a test execution or independent pass receipt",
                    "runtimeBindingEstablished":false,"observedPass":false,"publicationAuthorized":false}));
            }
        }
        if supported{result.extend(cases);}
    }
    Ok(result)
}
fn rust_call_parts<'a>(expr:&'a syn::Expr,locals:&BTreeMap<String,Value>)->Option<(Vec<String>,&'a syn::ExprCall)>{
    let syn::Expr::Call(call)=expr else{return None;};let syn::Expr::Path(path)=call.func.as_ref()else{return None;};
    if path.qself.is_some()||path.path.segments.iter().any(|s|!s.arguments.is_empty()){return None;}
    let parts=path.path.segments.iter().map(|s|s.ident.to_string()).collect::<Vec<_>>();
    if parts.first().is_none_or(|name|locals.contains_key(name)){return None;}Some((parts,call))
}
fn rust_contracts(snapshot:&Value,source:&str,path:&str,entry:&Value,binding:&Value,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
    use syn::{Item,Stmt,Expr,Pat,spanned::Spanned,parse::Parser};
    crate::reasoning::source::admit_rust_source(source,memory,cancel)?;
    let file=syn::parse_file(source).map_err(|error|format!("E_SYNTAX: original Rust contract source: {error}"))?;
    let mut imports=BTreeMap::new();let mut shadow_json=false;let mut shadow_assert=false;
    for item in &file.items{
        match item{Item::Use(u)=>super::rust_source::uses(&u.tree,"",&mut imports),
            Item::Macro(m)=>{shadow_json|=m.ident.as_ref().is_some_and(|id|id=="json");shadow_assert|=m.ident.as_ref().is_some_and(|id|id=="assert_eq");},
            Item::Mod(m) if m.ident=="serde_json"||m.ident=="std"=>return Ok(vec![]),_=>{}}
    }
    shadow_assert|=imports.contains_key("assert_eq");
    let parameters=binding["parameters"].as_array().ok_or("E_INVARIANT: original Rust contract argument names")?;
    let mut pending=Vec::new();let mut call_paths=vec![];let sha=python_source::raw_digest(source);
    for item in &file.items{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original Rust contract discovery".into());}
        let Item::Fn(function)=item else{continue;};
        if !function.attrs.iter().any(|a|a.path().is_ident("test"))||
            function.attrs.iter().any(|a|!["test","doc","allow","warn","deny","forbid"].contains(&super::rust_source::path(a.path()).as_str()))||
            !function.sig.inputs.is_empty()||function.sig.asyncness.is_some()||function.sig.unsafety.is_some(){continue;}
        let mut locals=BTreeMap::new();let mut cases=Vec::new();let mut supported=true;
        for statement in &function.block.stmts{
            if let Stmt::Local(local)=statement{
                let Pat::Ident(id)=&local.pat else{supported=false;break;};
                if id.mutability.is_some()||id.by_ref.is_some()||id.subpat.is_some(){supported=false;break;}
                let Some(init)=local.init.as_ref().filter(|row|row.diverge.is_none())else{supported=false;break;};
                let Some(value)=super::rust_source::contract_literal(&init.expr,&imports,&locals,shadow_json)else{supported=false;break;};
                locals.insert(id.ident.to_string(),value);continue;
            }
            let mac=match statement{Stmt::Macro(m)=>&m.mac,Stmt::Expr(Expr::Macro(m),_)=>&m.mac,_=>{supported=false;break;}};
            let alias=super::rust_source::path(&mac.path);
            if alias!="std::assert_eq"&&(alias!="assert_eq"||shadow_assert){supported=false;break;}
            let Ok(args)=syn::punctuated::Punctuated::<Expr,syn::Token![,]>::parse_terminated.parse2(mac.tokens.clone())else{supported=false;break;};
            if args.len()!=2{supported=false;break;}
            let (left,right)=(&args[0],&args[1]);
            let (parts,call,output)=if let Some((parts,call))=rust_call_parts(left,&locals){
                (parts,call,right)
            }else if let Some((parts,call))=rust_call_parts(right,&locals){(parts,call,left)}else{continue;};
            if call.args.len()!=parameters.len(){continue;}
            let Some(values)=call.args.iter().map(|arg|super::rust_source::contract_literal(arg,&imports,&locals,shadow_json)).collect::<Option<Vec<_>>>()else{continue;};
            let Some(output)=super::rust_source::contract_literal(output,&imports,&locals,shadow_json)else{continue;};
            let input=Value::Object(parameters.iter().zip(values).map(|(key,value)|Ok((key.as_str().ok_or("E_INVARIANT: trusted original Rust parameter name")?.to_owned(),value))).collect::<Result<_,String>>()?);
            if super::rust_repository::validate_inputs(snapshot,entry,std::iter::once(&input)).is_err(){continue;}
            let span=mac.span().byte_range();let Some(original)=source.get(span.clone())else{return Err("E_SOURCE: original Rust assertion byte span".into());};
            let id=digest("control.engineering.original-assertion",&json!({"path":path,"sourceSha256":sha,"startByte":span.start,"endByte":span.end,"entry":entry,"input":input,"output":output}))?;
            cases.push((parts,json!({"id":id,"sourceRoot":format!("sha256:{sha}"),"sourcePath":path,"sourceSha256":sha,"assertionSha256":python_source::raw_digest(original),
                "startByte":span.start,"endByte":span.end,"sourceFunction":function.sig.ident.to_string(),"entry":entry,"input":input,"output":output,
                "authority":"statically declared exact expected behavior under an original test module path; not a test execution or independent pass receipt",
                "runtimeBindingEstablished":false,"observedPass":false,"publicationAuthorized":false})));
        }
        if supported{for (parts,case) in cases{call_paths.push(parts.clone());pending.push((parts,case));}}
    }
    if pending.is_empty(){return Ok(vec![]);}
    let routes=super::rust_linker::contract_routes(snapshot,path,&nonempty(entry,"path")?,&nonempty(entry,"symbol")?,&call_paths,memory,cancel)?;
    Ok(pending.into_iter().filter_map(|(parts,case)|routes.contains(&parts.join("::")).then_some(case)).collect())
}
fn suspended(state:&Value,blocker:Value)->Result<Value,String>{
    Ok(json!({"state":"suspended","complete":false,"objectiveComplete":false,"blocker":blocker,
        "checkpoint":{"state":state,"digest":digest("control.engineering.repository-contract-cursor",state)?},
        "progress":{"sourceUnitsProcessed":state["index"],"stage":state["phase"]},"externalEffectsAuthorized":false}))
}
pub(super) fn run(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let pin=digest("control.engineering.repository-contract-input",&json!({"snapshot":required(q,"snapshot")?,"entry":required(q,"entry")?,"contractPaths":q["contractPaths"]}))?;
    let mut state=if let Some(cursor)=q.get("checkpoint"){
        let state=required(cursor,"state")?;if cursor["digest"]!=digest("control.engineering.repository-contract-cursor",state)?||state["binding"]!=pin||
            state["schema"]!="asterion.control.repository-contract-cursor/1"{return Err("E_REVISION: original contract source selection changed".into());}state.clone()
    }else{
        if q["snapshot"]["files"].as_array().ok_or("E_SOURCE: original repository files")?.iter().any(|row|row.get("syntax").is_some()){
            return Err("E_SCOPE: original contracts require native syntax from exact source bytes".into());}
        json!({"schema":"asterion.control.repository-contract-cursor/1","binding":pin,"phase":"link","index":0,"contracts":[],"sourceUnits":[]})
    };
    if cancel.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
    let reserve=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&state)?.saturating_mul(2));
    let Some(available)=memory.checked_sub(reserve).filter(|m|*m>0)else{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(1)}));};
    if state["phase"]=="link"{
        let linked=match repository::import(&json!({"snapshot":q["snapshot"],"entry":q["entry"],"grant":{"memoryBytes":available}}),cancel){
            Ok(linked)=>linked,
            Err(error) if error.starts_with("E_CANCELLED:")=>return suspended(&state,json!({"kind":"interrupted"})),
            Err(error) if error.starts_with("E_RESOURCE:")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(available.saturating_mul(2)),"detail":error})),
            Err(error)=>return Err(error),
        };
        state["targetBinding"]=linked["originalEntryBinding"].clone();state["snapshotDigest"]=linked["snapshotDigest"].clone();state["programDigest"]=linked["programDigest"].clone();
        state["resolvedSymbols"]=linked["resolvedSymbols"].clone();state["closureDigest"]=linked["closureDigest"].clone();state["sourceClosure"]=linked["sourceClosure"].clone();if q["entry"]["language"]=="kotlin"{state["kotlinDeclarations"]=linked["declarationBindings"].clone();}
        state["phase"]=json!("scan");return suspended(&state,Value::Null);
    }
    if state["phase"]!="scan"{return Err("E_CHECKPOINT: original contract stage".into());}
    let files=q["snapshot"]["files"].as_array().ok_or("E_SOURCE: original repository files")?;
    let chosen=q.get("contractPaths").map(|v|v.as_array().ok_or("E_TYPE: original contract path selection")).transpose()?;
    if let Some(paths)=chosen{
        if paths.iter().any(|path|!files.iter().any(|row|row["path"]==*path)){return Err("E_SCOPE: selected contract path outside exact repository snapshot".into());}
    }
    let source_units=files.iter().filter(|row|chosen.is_none_or(|paths|paths.contains(&row["path"]))).collect::<Vec<_>>();
    let mut index=state["index"].as_u64().ok_or("E_CHECKPOINT: original contract source index")? as usize;
    // Every admitted direct static route must spell the original symbol in
    // an import or call. On ASCII source only, exact substring absence is
    // therefore a conservative exclusion proof (Unicode normalization is
    // deliberately not guessed). Batch inexpensive exclusions under a
    // renewable scan grant instead of rehydrating the snapshot per file.
    let symbol=nonempty(&q["entry"],"symbol")?;
    let rust=q["entry"]["language"]=="rust";let java=q["entry"]["language"]=="java";let kotlin=q["entry"]["language"]=="kotlin";
    let scan_grant=q["grant"]["steps"].as_u64().unwrap_or(4096);
    let mut skipped=0u64;let mut staged=0u64;
    while index<source_units.len()&&skipped<scan_grant{
        if cancel.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
        let row=source_units[index];let path=nonempty(row,"path")?;
        let source=row["source"].as_str().ok_or("E_SOURCE: original contract source bytes")?;
        let matching_language=if rust{path.ends_with(".rs")}else if java{path.ends_with(".java")}else if kotlin{path.ends_with(".kt")}else{path.ends_with(".py")&&row["module"].is_string()};
        let status=if !matching_language||state["targetBinding"]["sourcePath"]==path{"outside-admitted-static-contract-profile"}
            else if symbol.is_ascii()&&source.is_ascii()&&!source.contains(&symbol){"original-ascii-symbol-absent"}
            else{break;};
        let receipt=json!({"path":path,"state":status,"contracts":0});
        staged=staged.saturating_add(resident_bytes(&receipt)?.saturating_mul(2));
        if staged>available{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(staged)}));}
        state["sourceUnits"].as_array_mut().ok_or("E_CHECKPOINT: contract sources")?.push(receipt);
        index+=1;skipped+=1;state["index"]=json!(index);
    }
    if index>=source_units.len(){
        return Ok(json!({"schema":"asterion.control.repository-contracts/1","state":"contracts-discovered","complete":true,"objectiveComplete":false,
            "entry":q["entry"],"snapshotDigest":state["snapshotDigest"],"programDigest":state["programDigest"],"contracts":state["contracts"],"sourceUnits":state["sourceUnits"],
            "resolvedSymbols":state["resolvedSymbols"],"closureDigest":state["closureDigest"],"sourceClosure":state["sourceClosure"],
            "scope":"admitted direct static expected-value assertions; no host test runner or general repository test qualification",
            "contractDiscoveryCompleteForUnrestrictedSource":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}));
    }
    if skipped>=scan_grant&&skipped>0{return suspended(&state,Value::Null);}
    let available=available.saturating_sub(staged);
    let row=source_units[index];let path=nonempty(row,"path")?;
    let mut found=vec![];let mut status="outside-admitted-static-contract-profile".to_string();
    if !rust&&!java&&!kotlin&&path.ends_with(".py")&&state["targetBinding"]["sourcePath"]!=path{
        if let Some(module)=row["module"].as_str(){
            match python_contracts(row["source"].as_str().ok_or("E_SOURCE: original contract bytes")?,&path,module,&q["entry"],&state["targetBinding"],available,cancel){
                Ok(cases)=>{found=cases;status="scanned-static-assertions".into();},
                Err(error) if error.starts_with("E_CANCELLED:")=>return suspended(&state,json!({"kind":"interrupted"})),
                Err(error) if error.starts_with("E_RESOURCE:")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(available.saturating_mul(2)),"detail":error})),
                Err(error) if error.starts_with("E_SYNTAX:")=>{status="source-syntax-unresolved".into();},
                Err(error)=>return Err(error),
            }
        }
    }
    if kotlin&&path.ends_with(".kt")&&state["targetBinding"]["sourcePath"]!=path{
        match crate::reasoning::source::kotlin::contract_cases(row["source"].as_str().ok_or("E_SOURCE: original Kotlin contract bytes")?,&path,&q["entry"],&state["targetBinding"],&state["kotlinDeclarations"],available,cancel){
            Ok(cases)=>{found=cases;status="scanned-static-kotlin-assertions".into();},
            Err(error) if error.starts_with("E_CANCELLED:")=>return suspended(&state,json!({"kind":"interrupted"})),
            Err(error) if error.starts_with("E_RESOURCE:")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(available.saturating_mul(2)),"detail":error})),
            Err(error) if error.starts_with("E_SOURCE:")||error.starts_with("E_UNSUPPORTED:")=>{status="source-syntax-unresolved".into();},
            Err(error)=>return Err(error),
        }
    }
    if q["entry"]["language"]=="rust"&&path.ends_with(".rs")&&state["targetBinding"]["sourcePath"]!=path{
        match rust_contracts(&q["snapshot"],row["source"].as_str().ok_or("E_SOURCE: original Rust contract bytes")?,&path,&q["entry"],&state["targetBinding"],available,cancel){
            Ok(cases)=>{found=cases;status="scanned-static-rust-assertions".into();},
            Err(error) if error.starts_with("E_CANCELLED:")=>return suspended(&state,json!({"kind":"interrupted"})),
            Err(error) if error.starts_with("E_RESOURCE:")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(available.saturating_mul(2)),"detail":error})),
            Err(error) if error.starts_with("E_SYNTAX:")||error.starts_with("E_DEPENDENCY:")||error.starts_with("E_SCOPE:")=>{status=format!("source-contract-route-unresolved: {error}");},
            Err(error)=>return Err(error),
        }
    }
    if java&&path.ends_with(".java")&&state["targetBinding"]["sourcePath"]!=path{
        match crate::reasoning::source::java_values::contracts(row["source"].as_str().ok_or("E_SOURCE: original Java contract bytes")?,&path,&q["entry"],&state["targetBinding"],available,cancel){
            Ok(cases)=>{found=cases;status="scanned-static-java-value-assertions".into();},
            Err(error) if error.starts_with("E_CANCELLED:")=>return suspended(&state,json!({"kind":"interrupted"})),
            Err(error) if error.starts_with("E_RESOURCE:")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(available.saturating_mul(2)),"detail":error})),
            Err(error) if error.starts_with("E_SOURCE:")||error.starts_with("E_SCOPE:")=>{status=format!("source-contract-route-unresolved: {error}");},
            Err(error)=>return Err(error),
        }
    }
    let size=resident_bytes(&json!(found))?.saturating_mul(2);
    if size>available{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(size)}));}
    state["sourceUnits"].as_array_mut().ok_or("E_CHECKPOINT: contract sources")?.push(json!({"path":path,"state":status,"contracts":found.len()}));
    state["contracts"].as_array_mut().ok_or("E_CHECKPOINT: contract results")?.extend(found);
    state["index"]=json!(index+1);suspended(&state,Value::Null)
}
