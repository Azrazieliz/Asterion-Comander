//! Original Rust syntax frontend resides in control-source-compiler. Host
//! source admission and exact repository repair/evaluation remain here.
use super::{analysis,digest,nonempty,program,required,python_source::raw_digest};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use syn::{spanned::Spanned,FnArg,Item,Pat,Type};
pub(super) use control_source_compiler::rust_semantics::{path,uses,use_has_glob,exact_import,standard_variant,contract_literal,rewrite_json_macro,declaration_profiles};
use control_source_compiler::rust_semantics::{Projection,projection,exact_return_projection,primitive_return_type};
pub(crate) fn import(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let source=required(q,"source")?.as_str().ok_or("E_TYPE: exact original Rust source")?;let _entry=nonempty(q,"entry")?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let admitted=crate::reasoning::source::admit_rust_source(source,memory,cancel)?;
 control_source_compiler::rust_semantics::import(&crate::reasoning::source::c_values::NativeSourceHost,q,admitted,cancel)
}
fn rust_literal(value:&Value)->Result<String,String>{
    Ok(match value{Value::Null=>"null".into(),Value::Bool(b)=>b.to_string(),Value::Number(n) if n.is_i64()||n.is_u64()=>n.to_string(),
        Value::String(s)=>format!("{s:?}"),Value::Array(a)=>format!("[{}]",a.iter().map(rust_literal).collect::<Result<Vec<_>,_>>()?.join(", ")),
        Value::Object(o)=>format!("{{{}}}",o.iter().map(|(k,v)|Ok(format!("{k:?}: {}",rust_literal(v)?))).collect::<Result<Vec<_>,String>>()?.join(", ")),
        _=>return Err("E_UNSUPPORTED: Rust floating-point reconstruction requires an admitted numeric profile".into())})
}
#[derive(Clone)]
struct Emitter{parameters:BTreeMap<String,Projection>,functions:BTreeMap<String,Vec<Projection>>,call_names:BTreeMap<String,String>,
    lexical:BTreeMap<String,(String,Projection)>,next_local:usize}
impl Emitter{
    fn original_input<'a>(&self,node:&'a Value)->Result<(&'a str,Projection),String>{
        let name=node["path"].as_str().and_then(|v|v.strip_prefix('/')).filter(|v|!v.contains('/')&&!v.contains('~')).ok_or("E_SCOPE: Rust native input must name an exact original parameter")?;
        let ty=*self.parameters.get(name).ok_or("E_SCOPE: Rust reconstructed input not in original signature")?;Ok((name,ty))
    }
    fn lexical_value(&self,node:&Value)->Result<(&str,Projection),String>{
        let id=nonempty(node,"name")?;
        self.lexical.get(&id).map(|(name,ty)|(name.as_str(),*ty)).ok_or_else(||"E_SCOPE: reconstructed Rust lexical identity is outside its original scope".into())
    }
    fn local_projection(&self,node:&Value)->Projection{
        match node["op"].as_str(){
            Some("input")=>self.original_input(node).map(|(_,ty)|match ty{Projection::BorrowedValue=>Projection::Value,other=>other}).unwrap_or(Projection::Value),
            Some("var")=>self.lexical_value(node).map(|(_,ty)|ty).unwrap_or(Projection::Value),
            Some("const") if node["value"].is_boolean()=>Projection::Bool,
            Some("const") if node["value"].is_string()=>Projection::Str,
            Some("compare"|"and"|"or")=>Projection::Bool,
            _=>Projection::Value,
        }
    }
    fn local_name(&mut self)->Result<String,String>{
        loop{
            let name=format!("__asterion_local_{}",self.next_local);
            self.next_local=self.next_local.checked_add(1).ok_or("E_RESOURCE: Rust reconstruction lexical identity counter")?;
            if !self.parameters.contains_key(&name)&&!self.functions.contains_key(&name)&&!self.call_names.values().any(|path|path==&name){return Ok(name);}
        }
    }
    fn let_value(&self,node:&Value,depth:usize)->Result<String,String>{
        let bindings=node["bindings"].as_array().ok_or("E_TYPE: Rust lexical reconstruction bindings")?;
        let mut scope=self.clone();let mut statements=Vec::new();
        for binding in bindings{
            let id=nonempty(binding,"name")?;let value=required(binding,"value")?;
            let ty=scope.local_projection(value);
            let expression=scope.argument(value,ty,depth+1)?;
            let name=scope.local_name()?;
            statements.push(format!("let {name} = {expression};"));
            // WP09 bindings are sequential. The next expression sees exactly
            // the new lexical identity; earlier shadowed names are not reused.
            scope.lexical.insert(id,(name,ty));
        }
        let result=scope.value(&node["body"],depth+1)?;
        Ok(format!("{{ {} {result} }}",statements.join(" ")))
    }
    fn value(&self,node:&Value,depth:usize)->Result<String,String>{
        if depth>256{return Err("E_RESOURCE: Rust reconstruction stack admission".into());}
        Ok(match node["op"].as_str().unwrap_or(""){
            "const"=>format!("::serde_json::json!({})",rust_literal(&node["value"]) ?),
            "input"=>{let (name,_)=self.original_input(node)?;format!("::serde_json::json!({name})")},
            "var"=>{let (name,ty)=self.lexical_value(node)?;if ty==Projection::Value{format!("{name}.clone()")}else{format!("::serde_json::json!({name})")}},
            "let"=>self.let_value(node,depth+1)?,
            "record"=>format!("::serde_json::json!({{{}}})",node["fields"].as_object().ok_or("E_TYPE: Rust record reconstruction")?.iter().map(|(k,v)|Ok(format!("{k:?}: {}",self.value(v,depth+1)?))).collect::<Result<Vec<_>,String>>()?.join(", ")),
            "array"=>format!("::serde_json::json!([{}])",node["items"].as_array().ok_or("E_TYPE: Rust array reconstruction")?.iter().map(|v|self.value(v,depth+1)).collect::<Result<Vec<_>,_>>()?.join(", ")),
            "if"=>format!("(if {} {{ {} }} else {{ {} }})",self.boolean(&node["condition"],depth+1)?,self.value(&node["then"],depth+1)?,self.value(&node["else"],depth+1)?),
            "call"=>{
                let f=nonempty(node,"name")?;let types=self.functions.get(&f).ok_or("E_DEPENDENCY: reconstructed Rust callable not owned by exact original source")?;
                let args=node["args"].as_array().filter(|v|v.len()==types.len()).ok_or("E_TYPE: Rust reconstruction arity")?;
                format!("{}({})",self.call_names.get(&f).unwrap_or(&f),args.iter().zip(types).map(|(arg,ty)|self.argument(arg,*ty,depth+1)).collect::<Result<Vec<_>,_>>()?.join(", "))
            },
            "compare"|"and"|"or"=>format!("::serde_json::json!({})",self.boolean(node,depth+1)?),
            _=>return Err("E_UNSUPPORTED: Rust candidate requires additional type-aware source reconstruction".into()),
        })
    }
    fn boolean(&self,node:&Value,depth:usize)->Result<String,String>{
        if depth>256{return Err("E_RESOURCE: Rust boolean reconstruction stack admission".into());}
        Ok(match node["op"].as_str().unwrap_or(""){
            "const"=>node["value"].as_bool().ok_or("E_TYPE: Rust boolean reconstruction")?.to_string(),
            "input"=>{let (name,ty)=self.original_input(node)?;if ty!=Projection::Bool{return Err("E_TYPE: Rust condition not original bool parameter".into());}name.into()},
            "var"=>{let (name,ty)=self.lexical_value(node)?;if ty!=Projection::Bool{return Err("E_TYPE: Rust lexical condition is not an admitted bool".into());}name.into()},
            "compare" if node["operator"]=="in"=>{
                let args=node["args"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: Rust raw equality reconstruction")?;
                if args[1]["op"]!="array"{return Err("E_UNSUPPORTED: Rust membership is not singleton raw equality".into());}
                let other=args[1]["items"].as_array().filter(|v|v.len()==1).ok_or("E_UNSUPPORTED: Rust membership is not singleton raw equality")?;
                format!("({} == {})",self.value(&args[0],depth+1)?,self.value(&other[0],depth+1)?)
            },
            "and"|"or"=>{
                let op=if node["op"]=="and"{" && "}else{" || "};let values=node["items"].as_array().filter(|v|!v.is_empty()).ok_or("E_TYPE: Rust boolean operation")?;
                format!("({})",values.iter().map(|v|self.boolean(v,depth+1)).collect::<Result<Vec<_>,_>>()?.join(op))
            },
            _=>return Err("E_UNSUPPORTED: Rust conditional expression needs independently admitted typed reconstruction".into()),
        })
    }
    fn argument(&self,node:&Value,expected:Projection,depth:usize)->Result<String,String>{
        match expected{
            Projection::Value=>self.value(node,depth),Projection::BorrowedValue=>Ok(format!("&({})",self.value(node,depth)?)),Projection::Bool=>self.boolean(node,depth),
            Projection::Str|Projection::String=>match node["op"].as_str(){
                Some("const")=>{let v=node["value"].as_str().ok_or("E_TYPE: Rust string argument")?;Ok(if expected==Projection::String{format!("{v:?}.to_owned()")}else{format!("{v:?}")})},
                Some("input")=>{let (n,ty)=self.original_input(node)?;match (ty,expected){(Projection::Str,Projection::Str)=>Ok(n.into()),(Projection::String,Projection::Str)=>Ok(format!("{n}.as_str()")),(Projection::String,Projection::String)=>Ok(format!("{n}.clone()")),(Projection::Str,Projection::String)=>Ok(format!("{n}.to_owned()")),_=>Err("E_TYPE: Rust dynamic string argument requires typed projection".into())}},
                Some("var")=>{let(n,ty)=self.lexical_value(node)?;match (ty,expected){(Projection::String,Projection::String)=>Ok(format!("{n}.clone()")),(Projection::Str,Projection::Str)=>Ok(n.into()),(Projection::String,Projection::Str)=>Ok(format!("&{n}")),_=>Err("E_TYPE: Rust lexical string projection changed".into())}},
                _=>Err("E_UNSUPPORTED: Rust dynamic string argument reconstruction".into()),
            },
            integer=>{
                if node["op"]=="input"{let(n,ty)=self.original_input(node)?;if ty!=integer{return Err("E_TYPE: Rust integer argument type changed".into());}return Ok(n.into());}
                if node["op"]=="var"{let(n,ty)=self.lexical_value(node)?;if ty!=integer{return Err("E_TYPE: Rust lexical integer projection changed".into());}return Ok(n.into());}
                if node["op"]!="const"{return Err("E_UNSUPPORTED: Rust integer expression requires exact overflow semantics".into());}
                let v=&node["value"];let suffix=match integer{
                    Projection::I64 if v.as_i64().is_some()=>"i64",Projection::U64 if v.as_u64().is_some()=>"u64",
                    Projection::I32 if v.as_i64().is_some_and(|n|i32::try_from(n).is_ok())=>"i32",Projection::U32 if v.as_u64().is_some_and(|n|u32::try_from(n).is_ok())=>"u32",
                    Projection::Usize if v.as_u64().is_some_and(|n|u32::try_from(n).is_ok())=>"usize",
                    _=>return Err("E_TYPE: Rust literal outside original portable integer parameter".into()),
                };Ok(format!("{v}{suffix}"))
            }
        }
    }
}

/// Reconstruct only the original owned entry body from a source-bound native
/// repair. Keep its signature and every original helper intact, then reparse
/// the exact revised Rust bytes and prepare source-disjoint execution checks.
pub(crate) fn propose(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let source=required(q,"source")?.as_str().ok_or("E_TYPE: exact original Rust source")?;
    let entry=nonempty(q,"entry")?;let candidate=required(q,"candidate")?;let proposal=required(candidate,"sourceProposal")?;
    let original=import(q,cancel)?;let native=required(candidate,"program")?;
    if original["binding"]["sourceSha256"]!=json!(nonempty(q,"sourceSha256")?)||proposal["beforeDigest"]!=original["binding"]["programDigest"]||
        proposal["afterDigest"]!=candidate["programDigest"]||candidate["programDigest"]!=digest("control.engineering.source",native)?||proposal["replacementProgram"]!=*native||
        proposal["nativeAuthoredReplacement"]!=true||proposal["beforeDigest"]==proposal["afterDigest"]{
        return Err("E_REVISION: repair candidate changed original Rust source identity".into());
    }
    if original["program"]["functions"]!=native["functions"]{return Err(super::repository_revision::candidate_error("E_SCOPE: Rust candidate changes original owned helper semantics".into()));}
    analysis::pure_closed(native)?;
    let parsed=syn::parse_file(source).map_err(|e|format!("E_SOURCE: Rust original syntax: {e}"))?;
    let mut imports=BTreeMap::new();for item in &parsed.items{if let Item::Use(u)=item{uses(&u.tree,"",&mut imports);}}
    let mut parameters=BTreeMap::new();let mut functions=BTreeMap::new();
    for item in &parsed.items{if let Item::Fn(f)=item{
        let name=f.sig.ident.to_string();if name!=entry&&native["functions"].get(&name).is_none(){continue;}
        let mut signature=Vec::new();for arg in &f.sig.inputs{
            let FnArg::Typed(arg)=arg else{return Err("E_SCOPE: Rust source reconstruction receiver".into());};
            let Pat::Ident(id)=arg.pat.as_ref()else{return Err("E_SCOPE: Rust source reconstruction parameter".into());};
            let ty=projection(&arg.ty,&imports)?;signature.push(ty);if name==entry{parameters.insert(id.ident.to_string(),ty);}
        }
        functions.insert(name,signature);
    }}
    let emitter=Emitter{parameters,functions,call_names:BTreeMap::new(),lexical:BTreeMap::new(),next_local:0};if original["binding"]["returnProjection"].as_str().is_some_and(|p|p.starts_with("result-")||p.starts_with("option-")){return Err("E_UNSUPPORTED: Rust tagged result source reconstruction needs an exact source token witness".into());}let expression=if original["binding"]["returnProjection"]=="boolean"{emitter.boolean(&native["body"],0)}else if let Some(ty)=original["binding"]["returnProjection"].as_str().and_then(primitive_return_type){emitter.argument(&native["body"],ty,0)}else{emitter.value(&native["body"],0)}.map_err(candidate_projection_error)?;
    let binding=&original["binding"];let start=binding["bodyStartByte"].as_u64().ok_or("E_SOURCE: Rust body start")? as usize;let end=binding["bodyEndByte"].as_u64().ok_or("E_SOURCE: Rust body end")? as usize;
    let old=source.get(start..end).ok_or("E_SOURCE: Rust original body outside exact source")?;
    if binding["originalBody"]!=old{return Err("E_REVISION: Rust original body changed".into());}
    let replacement=format!("{{\n    {expression}\n}}");let revised=format!("{}{replacement}{}",&source[..start],&source[end..]);
    let relinked=import(&json!({"source":revised,"sourcePath":q["sourcePath"],"entry":entry,"grant":q["grant"]}),cancel)?;
    let cases=required(q,"cases")?;let roots=required(candidate,"trainingRoots")?;
    let rows=super::observations(cases,false)?;
    validate_inputs(source,&entry,rows.iter().map(|row|&row.input))?;
    Ok(json!({"schema":"asterion.control.rust-source-repair-proposal/1","state":"source-proposed","sourcePath":q["sourcePath"],"entry":entry,
        "beforeSha256":raw_digest(source),"afterSha256":raw_digest(&revised),"replacementSource":revised,"patch":{"startByte":start,"endByte":end,"before":old,"after":replacement},
        "originalEntrySignaturePreserved":true,"originalOwnedHelpersPreserved":true,"nativeReconstructionReparsed":true,
        "constructedProgramDigest":candidate["programDigest"],"relinkedProgramDigest":relinked["binding"]["programDigest"],
        "assessmentJobs":{"originalBehavior":super::evaluation::start_evaluation(&json!({"program":original["program"],"cases":cases,"trainingRoots":roots}))?,
            "constructedBehavior":super::evaluation::start_evaluation(&json!({"program":native,"cases":cases,"trainingRoots":roots}))?,
            "relinkedBehavior":super::evaluation::start_evaluation(&json!({"program":relinked["program"],"cases":cases,"trainingRoots":roots}))?},
        "nativeAssessmentPending":true,"hostCompilerQualificationPending":true,"written":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}


fn original_unit<'a>(snapshot:&'a Value,path:&str,sha:&str)->Result<&'a str,String>{
    let source=snapshot["files"].as_array().into_iter().flatten().find(|row|row["path"]==path).and_then(|row|row["source"].as_str()).ok_or("E_SOURCE: linked Rust original unit missing")?;
    if raw_digest(source)!=sha{return Err("E_REVISION: linked Rust original source changed".into());}Ok(source)
}
fn original_signature(source:&str,symbol:&str)->Result<Vec<(String,Projection)>,String>{
    let parsed=syn::parse_file(source).map_err(|e|format!("E_SOURCE: original Rust signature syntax: {e}"))?;
    let mut imports=BTreeMap::new();for item in &parsed.items{if let Item::Use(u)=item{uses(&u.tree,"",&mut imports);}}
    let mut functions=parsed.items.iter().filter_map(|item|if let Item::Fn(f)=item{if f.sig.ident==symbol{Some(f)}else{None}}else{None});
    let function=functions.next().ok_or("E_SOURCE: original Rust function definition missing")?;if functions.next().is_some(){return Err("E_SCOPE: ambiguous original Rust signature".into());}
    function.sig.inputs.iter().map(|arg|{
        let FnArg::Typed(arg)=arg else{return Err("E_SCOPE: unsupported original Rust receiver".into());};
        let Pat::Ident(id)=arg.pat.as_ref()else{return Err("E_SCOPE: unsupported original Rust parameter".into());};
        Ok((id.ident.to_string(),projection(&arg.ty,&imports)?))
    }).collect()
}
/// Validate named JSON argument projections against the original signature,
/// rather than executing an impossible Rust call through an untyped JSON AST.
pub(super) fn validate_inputs<'a>(source:&str,symbol:&str,inputs:impl IntoIterator<Item=&'a Value>)->Result<Value,String>{
    let signature=original_signature(source,symbol)?;
    let mut profile=serde_json::Map::new();
    for(name,ty) in &signature{profile.insert(name.clone(),json!(format!("{ty:?}")));}
    for input in inputs{
        let values=input.as_object().ok_or("E_TYPE: original Rust function input must be a named argument object")?;
        for(name,ty) in &signature{
            let value=values.get(name).ok_or_else(||format!("E_INPUT: original Rust parameter {name} is missing"))?;
            let valid=match ty{
                Projection::Value|Projection::BorrowedValue=>true,Projection::ValueSlice|Projection::ValueVector=>value.is_array(),
                Projection::Str|Projection::String=>value.is_string(),
                Projection::Bool=>value.is_boolean(),
                Projection::I64=>value.as_i64().is_some(),Projection::U64=>value.as_u64().is_some(),
                Projection::I32=>value.as_i64().is_some_and(|v|i32::try_from(v).is_ok()),
                Projection::U32=>value.as_u64().is_some_and(|v|u32::try_from(v).is_ok()),
                Projection::Usize=>value.as_u64().is_some_and(|v|usize::try_from(v).is_ok()),
                Projection::JsonArray|Projection::JsonObject|Projection::LocalVector|Projection::VectorJsonPair|Projection::StringSet|Projection::OrderedSetMap|Projection::ResultOrderedSetMap|Projection::ResultVectorJsonPair|Projection::ResultJson|Projection::ResultBool|Projection::ResultStr|Projection::ResultString|Projection::ResultI64|Projection::OptionJson|Projection::OptionBool|Projection::OptionStr|Projection::OptionString|Projection::OptionI64=>false,
            };
            if !valid{return Err(format!("E_TYPE: original Rust parameter {name} is not representable as {ty:?}"));}
        }
    }
    Ok(json!({"parameters":profile,"usizeBits":usize::BITS,"namedArgumentsValidated":true,"hostCompilerQualificationPending":true}))
}
fn candidate_projection_error(error:String)->String{
    // At this point the original source and native program were pinned and
    // validated. An inexpressible typed argument is a candidate refusal, not
    // a stale source revision or a reason to consume final held evidence.
    if error.starts_with("E_TYPE:")||error.starts_with("E_DEPENDENCY:"){
        format!("{}{error}",super::repository_revision::CANDIDATE_REJECTION)
    }else{super::repository_revision::candidate_error(error)}
}
/// Emit a linked native repair only through directly witnessed original Rust
/// call paths. A newly invented import or a rewritten helper needs separate
/// source ownership and qualification; neither is silently inlined here.
pub(super) fn linked_patch(snapshot:&Value,original:&Value,candidate:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let binding=&original["originalEntryBinding"];let path=nonempty(binding,"sourcePath")?;let sha=nonempty(binding,"sourceSha256")?;
    let entry=nonempty(binding,"entry")?;let module=nonempty(binding,"module")?;let source=original_unit(snapshot,&path,&sha)?;
    let native=required(candidate,"program")?;let proposal=required(candidate,"sourceProposal")?;
    if proposal["beforeDigest"]!=original["programDigest"]||proposal["afterDigest"]!=candidate["programDigest"]||
        candidate["programDigest"]!=digest("control.engineering.source",native)?||proposal["replacementProgram"]!=*native||
        proposal["nativeAuthoredReplacement"]!=true||proposal["beforeDigest"]==proposal["afterDigest"]{
        return Err("E_REVISION: linked Rust repair changed original source identity".into());
    }
    if original["program"]["functions"]!=native["functions"]{return Err(super::repository_revision::candidate_error("E_SCOPE: linked Rust candidate changes original owned helper semantics".into()));}
    analysis::pure_closed(native)?;
    let parameters=original_signature(source,&entry)?.into_iter().collect::<BTreeMap<_,_>>();
    let mut paths:BTreeMap<String,BTreeSet<String>>=BTreeMap::new();
    for route in original["dependencyRoutes"].as_array().ok_or("E_PROVENANCE: original Rust call routes required")?{
        if route["fromModule"]==module&&route["fromSymbol"]==entry{
            paths.entry(nonempty(route,"qualifiedSymbol")?).or_default().insert(nonempty(route,"originalCall")?);
        }
    }
    let mut functions=BTreeMap::new();let mut call_names=BTreeMap::new();
    for symbol in original["resolvedSymbols"].as_array().ok_or("E_PROVENANCE: original Rust source symbols needed")?{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: linked Rust source reconstruction".into());}
        let id=nonempty(symbol,"qualifiedSymbol")?;
        let Some(names)=paths.get(&id).filter(|names|names.len()==1)else{continue;};
        let name=names.iter().next().unwrap().clone();
        // This path was reported directly from an exact original expression
        // and statically resolved to its owned function. Only Rust path
        // syntax is accepted, not arbitrary source fragments.
        let parsed=syn::parse_str::<syn::Path>(&name).map_err(|_|"E_SOURCE: original Rust call path syntax")?;
        if parsed.segments.iter().any(|part|!part.arguments.is_empty()){return Err("E_UNSUPPORTED: original Rust generic callable path".into());}
        let unit=original_unit(snapshot,&nonempty(symbol,"path")?,&nonempty(symbol,"sourceSha256")?)?;
        let types=original_signature(unit,&nonempty(symbol,"symbol")?)?.into_iter().map(|(_,ty)|ty).collect::<Vec<_>>();
        functions.insert(id.clone(),types);call_names.insert(id,name);
    }
    let emitter=Emitter{parameters,functions,call_names,lexical:BTreeMap::new(),next_local:0};if binding["returnProjection"].as_str().is_some_and(|p|p.starts_with("result-")||p.starts_with("option-")){return Err("E_UNSUPPORTED: linked Rust tagged result source reconstruction needs an exact source token witness".into());}let expression=if binding["returnProjection"]=="boolean"{emitter.boolean(&native["body"],0)}else if let Some(ty)=binding["returnProjection"].as_str().and_then(primitive_return_type){emitter.argument(&native["body"],ty,0)}else{emitter.value(&native["body"],0)}.map_err(candidate_projection_error)?;
    let start=binding["bodyStartByte"].as_u64().ok_or("E_SOURCE: original linked Rust body start")? as usize;let end=binding["bodyEndByte"].as_u64().ok_or("E_SOURCE: original linked Rust body end")? as usize;
    let old=source.get(start..end).ok_or("E_SOURCE: original linked Rust body span")?;if binding["originalBody"]!=old{return Err("E_REVISION: original linked Rust body changed".into());}
    let replacement=format!("{{\n    {expression}\n}}");let revised=format!("{}{replacement}{}",&source[..start],&source[end..]);
    Ok(json!({"schema":"asterion.control.rust-source-repair-proposal/1","state":"source-proposed","sourcePath":path,"entry":entry,
        "beforeSha256":sha,"afterSha256":raw_digest(&revised),"replacementSource":revised,"patch":{"startByte":start,"endByte":end,"before":old,"after":replacement},
        "originalEntrySignaturePreserved":true,"originalOwnedHelpersPreserved":true,"originalCallRoutesPreserved":true,
        "constructedProgramDigest":candidate["programDigest"],"nativeReconstructionReparsed":false,"nativeAssessmentPending":true,"hostCompilerQualificationPending":true,
        "written":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}

// Learned callable invention: reuse the exact original Rust parameter,
// lexical and argument emitter. The new bool-expression renderer below
// handles the original typed pure Boolean/control grammar generically;
// unsupported value ownership and arithmetic are refused. No existing source
// call is guessed, and emitted source requires complete independent re-link.
fn invented_type(ty:Projection)->Result<&'static str,String>{Ok(match ty{Projection::Bool=>"bool",Projection::I64=>"i64",Projection::U64=>"u64",Projection::I32=>"i32",Projection::U32=>"u32",Projection::Usize=>"usize",Projection::Str=>"&str",Projection::String=>"String",Projection::Value=>"serde_json::Value",Projection::BorrowedValue=>"&serde_json::Value",_=>return Err("E_UNSUPPORTED: invented Rust callable parameter projection".into())})}
fn invented_copy_type(ty:&str)->Result<Projection,String>{Ok(match ty{"bool"=>Projection::Bool,"i64"=>Projection::I64,"u64"=>Projection::U64,"i32"=>Projection::I32,"u32"=>Projection::U32,"usize"=>Projection::Usize,"&str"=>Projection::Str,_=>return Err("E_UNSUPPORTED: invented Rust callable captures require an immutable Copy value projection".into())})}
pub(super) fn invented_parameter_types(snapshot:&Value,symbol:&Value)->Result<Vec<Value>,String>{let bytes=original_unit(snapshot,&nonempty(symbol,"path")?,&nonempty(symbol,"sourceSha256")?)?;original_signature(bytes,&nonempty(symbol,"symbol")?)?.into_iter().map(|(_,ty)|Ok(json!(invented_type(ty)?))).collect()}
fn invented_bool_return(source:&str,symbol:&str)->Result<bool,String>{let parsed=syn::parse_file(source).map_err(|e|format!("E_SOURCE: Rust invented return signature {e}"))?;let mut functions=parsed.items.iter().filter_map(|i|if let Item::Fn(f)=i{if f.sig.ident==symbol{Some(f)}else{None}}else{None});let f=functions.next().ok_or("E_SCOPE: original Rust callable declaration missing")?;if functions.next().is_some(){return Err("E_SCOPE: original Rust callable declaration ambiguous".into());}let syn::ReturnType::Type(_,ty)=&f.sig.output else{return Ok(false);};Ok(projection(ty,&BTreeMap::new()).is_ok_and(|v|v==Projection::Bool))}
fn root_to_lexical(v:&mut Value,params:&BTreeSet<String>)->Result<(),String>{match v{Value::Object(o)=>{if o.get("op").and_then(Value::as_str)==Some("const"){return Ok(());}if o.get("op").and_then(Value::as_str)==Some("input"){let name=o.get("path").and_then(Value::as_str).and_then(|p|p.strip_prefix('/')).ok_or("E_SCOPE: original Rust named argument path")?;if !params.contains(name){return Err("E_SCOPE: original Rust root unexpected input projection".into());}*v=json!({"op":"var","name":name});return Ok(());}for child in o.values_mut(){root_to_lexical(child,params)?;}},Value::Array(a)=>for child in a{root_to_lexical(child,params)?;},_=>{}}Ok(())}
fn invented_operand_type(e:&Emitter,node:&Value)->Option<Projection>{match node["op"].as_str(){Some("input")=>e.original_input(node).ok().map(|(_,t)|t),Some("var")=>e.lexical_value(node).ok().map(|(_,t)|t),Some("const") if node["value"].is_boolean()=>Some(Projection::Bool),Some("const") if node["value"].is_string()=>Some(Projection::Str),Some("not"|"and"|"or"|"compare")=>Some(Projection::Bool),_=>None}}
fn invented_bool(e:&Emitter,node:&Value,bool_calls:&BTreeSet<String>,depth:usize)->Result<String,String>{
 if depth>256{return Err("E_RESOURCE: invented Rust expression stack".into());}let op=nonempty(node,"op")?;
 Ok(match op.as_str(){
  "const"|"input"|"var"=>e.boolean(node,depth)?,
  "not"=>format!("!({})",invented_bool(e,&node["value"],bool_calls,depth+1)?),
  "if"=>format!("(if {} {{ {} }} else {{ {} }})",invented_bool(e,&node["condition"],bool_calls,depth+1)?,invented_bool(e,&node["then"],bool_calls,depth+1)?,invented_bool(e,&node["else"],bool_calls,depth+1)?),
  "and"|"or"=>{let join=if op=="and"{" && "}else{" || "};let values=node["items"].as_array().filter(|v|v.len()==2).ok_or("E_UNSUPPORTED: exact binary Rust Boolean linkage")?;format!("({})",values.iter().map(|v|invented_bool(e,v,bool_calls,depth+1)).collect::<Result<Vec<_>,_>>()?.join(join))},
  "compare"=>{let args=node["args"].as_array().filter(|v|v.len()==2).ok_or("E_SCOPE: invented Rust comparison arity")?;let (rhs,operator)=if node["operator"]=="in"&&args[1]["op"]=="array"{(args[1]["items"].as_array().filter(|v|v.len()==1).ok_or("E_UNSUPPORTED: typed Rust equality requires singleton membership")?.first().unwrap(),"eq")}else{(&args[1],node["operator"].as_str().ok_or("E_SCOPE: invented Rust comparison operator")?)};let a=invented_operand_type(e,&args[0]);let b=invented_operand_type(e,rhs);if a.is_some()&&b.is_some()&&a!=b{return Err("E_TYPE: invented Rust comparison projection mismatch".into());}let ty=a.or(b).ok_or("E_UNSUPPORTED: invented Rust scalar comparison requires a typed operand")?;
   let token=match operator{"eq"=>"==","ne"=>"!=","lt" if ty.integer()=>"<","le" if ty.integer()=>"<=","gt" if ty.integer()=>">","ge" if ty.integer()=>">=",_=>return Err("E_UNSUPPORTED: invented Rust comparison operator".into())};
   if !matches!(ty,Projection::Bool|Projection::Str)&&!ty.integer(){return Err("E_UNSUPPORTED: invented Rust scalar comparison value profile".into());}let render=|n:&Value|if ty==Projection::Bool{invented_bool(e,n,bool_calls,depth+1)}else{e.argument(n,ty,depth+1)};format!("({} {token} {})",render(&args[0])?,render(rhs)?)},
  "call"=>{let name=nonempty(node,"name")?;if !bool_calls.contains(&name){return Err("E_UNSUPPORTED: invented Rust owned callable return type not witnessed Boolean".into());}let types=e.functions.get(&name).ok_or("E_SCOPE: invented Rust owned argument signature")?;let args=node["args"].as_array().filter(|a|a.len()==types.len()).ok_or("E_SCOPE: invented Rust call arity")?;let route=e.call_names.get(&name).ok_or("E_SCOPE: invented Rust call source route")?;format!("{route}({})",args.iter().zip(types).map(|(n,t)|if *t==Projection::Bool{invented_bool(e,n,bool_calls,depth+1)}else{e.argument(n,*t,depth+1)}).collect::<Result<Vec<_>,_>>()?.join(", "))},
  _=>return Err(format!("E_UNSUPPORTED: Rust invented callable owned expression {op}"))})
}
pub(super) fn verify_invented_signature(snapshot:&Value,declaration:&Value)->Result<(),String>{let path=nonempty(declaration,"path")?;let symbol=nonempty(declaration,"symbol")?;let source=snapshot["files"].as_array().into_iter().flatten().find(|f|f["path"]==path).and_then(|f|f["source"].as_str()).ok_or("E_SCOPE: invented Rust actual source unit missing")?;let types=original_signature(source,&symbol)?.into_iter().map(|(_,p)|invented_type(p).map(|v|json!(v))).collect::<Result<Vec<_>,_>>()?;if declaration["parameterTypes"]!=json!(types)||declaration["returnType"]!="bool"||!invented_bool_return(source,&symbol)?{return Err("E_EVIDENCE: actual new Rust source callable signature mismatch".into());}Ok(())}
pub(super) fn emit_invented_callable(snapshot:&Value,original:&Value,linked_owner:&Value,program:&Value,declaration:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let owner=&declaration["sourceOwner"];let owner_id=nonempty(declaration,"ownerCallableIdentity")?;let native=nonempty(declaration,"nativeName")?;let source_name=nonempty(declaration,"sourceName")?;let binding=&linked_owner["originalEntryBinding"];let path=nonempty(binding,"sourcePath")?;let sha=nonempty(binding,"sourceSha256")?;let module=nonempty(binding,"module")?;let entry=nonempty(binding,"entry")?;let source=original_unit(snapshot,&path,&sha)?;
 if owner["module"]!=module||owner["symbol"]!=entry||source.contains(source_name.as_str())||syn::parse_str::<syn::Ident>(&source_name).is_err()||!invented_bool_return(source,&entry)?{return Err("E_SCOPE: original Rust callable owner or invented declaration profile unavailable".into());}
 let original_params=original_signature(source,&entry)?;let params=original_params.iter().map(|(n,_)|n.clone()).collect::<BTreeSet<_>>();let mut root=linked_owner["program"]["body"].clone();root_to_lexical(&mut root,&params)?;if root!=original["program"]["functions"][&owner_id]["body"]||original["program"]["functions"][&owner_id]["parameters"]!=json!(original_params.iter().map(|(n,_)|n).collect::<Vec<_>>()){return Err("E_EVIDENCE: independently linked Rust owner body does not reproduce original reached declaration".into());}
 let function=program["functions"].get(&native).ok_or("E_SCOPE: invented Rust native declaration missing")?;let rows=declaration["parameters"].as_array().ok_or("E_SCOPE: invented Rust captures")?;let names=function["parameters"].as_array().filter(|v|v.len()==rows.len()).ok_or("E_SCOPE: invented Rust parameter correspondence")?;let mut types=vec![];let mut capture_lexical=BTreeMap::new();let mut capture_text=vec![];let mut source_types=vec![];
 for (row,n) in rows.iter().zip(names){let name=nonempty(row,"name")?;let ty=nonempty(row,"type")?;if *n!=name||syn::parse_str::<syn::Ident>(&name).is_err(){return Err("E_SCOPE: invented Rust capture identifier".into())};let t=invented_copy_type(&ty)?;if capture_lexical.insert(name.clone(),(name.clone(),t)).is_some(){return Err("E_SCOPE: duplicate invented Rust capture".into());}types.push(t);capture_text.push(format!("{name}: {ty}"));source_types.push(ty);}
 let mut functions=BTreeMap::new();let mut call_names=BTreeMap::new();let mut bool_calls=BTreeSet::new();let mut paths=BTreeMap::<String,BTreeSet<String>>::new();for route in linked_owner["dependencyRoutes"].as_array().ok_or("E_EVIDENCE: original Rust owner dependency routes")?{if route["fromModule"]==module&&route["fromSymbol"]==entry{paths.entry(nonempty(route,"qualifiedSymbol")?).or_default().insert(nonempty(route,"originalCall")?);}}
 for symbol in linked_owner["resolvedSymbols"].as_array().ok_or("E_EVIDENCE: original Rust owner source closure")?{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: invented Rust source callable".into());}let id=nonempty(symbol,"qualifiedSymbol")?;let Some(routes)=paths.get(&id).filter(|v|v.len()==1)else{continue;};let route=routes.iter().next().unwrap().clone();let parsed=syn::parse_str::<syn::Path>(&route).map_err(|_|"E_SCOPE: original Rust callable syntax")?;if parsed.segments.iter().any(|v|!v.arguments.is_empty()){return Err("E_UNSUPPORTED: original Rust generic call path".into());}
  let bytes=original_unit(snapshot,&nonempty(symbol,"path")?,&nonempty(symbol,"sourceSha256")?)?;let name=nonempty(symbol,"symbol")?;if invented_bool_return(bytes,&name)?{bool_calls.insert(id.clone());}functions.insert(id.clone(),original_signature(bytes,&name)?.into_iter().map(|(_,p)|p).collect());call_names.insert(id,route);}
 let closure=Emitter{parameters:BTreeMap::new(),functions:functions.clone(),call_names:call_names.clone(),lexical:capture_lexical,next_local:0};let invented=invented_bool(&closure,&function["body"],&bool_calls,0)?;
 functions.insert(native.clone(),types);call_names.insert(native.clone(),source_name.clone());bool_calls.insert(native.clone());let lexical=original_params.into_iter().map(|(n,t)|(n.clone(),(n,t))).collect();let emitter=Emitter{parameters:BTreeMap::new(),functions,call_names,lexical,next_local:0};let expression=invented_bool(&emitter,&program["functions"][&owner_id]["body"],&bool_calls,0)?;
 let start=binding["bodyStartByte"].as_u64().ok_or("E_SOURCE: original Rust owner body start")? as usize;let end=binding["bodyEndByte"].as_u64().ok_or("E_SOURCE: original Rust owner body end")? as usize;let before=source.get(start..end).ok_or("E_SCOPE: original Rust body byte span")?;if binding["originalBody"]!=before{return Err("E_INTEGRITY: original Rust source owner body changed".into());}
 let body=format!("{{\n    {expression}\n}}");let insertion=format!("\n\nfn {source_name}({}) -> bool {{\n    {invented}\n}}\n",capture_text.join(", "));let replacement=format!("{}{}{}{}",&source[..start],body,insertion,&source[end..]);
 let signature=json!({"path":path,"module":module,"symbol":source_name,"parameterTypes":source_types,"returnType":"bool","nativeName":native,"visibility":"private module"});Ok(json!({"schema":"asterion.control.invented-rust-source-callable/1","state":"source-proposed","language":"rust","sourcePath":path,"entry":entry,"beforeSha256":sha,"afterSha256":raw_digest(&replacement),"replacementSource":replacement,"patch":{"startByte":start,"endByte":end,"before":before,"after":format!("{body}{insertion}")},"helperInsertion":{"originalInsertionByte":end,"newDeclaration":signature,"insertedSource":insertion},"nativeAuthoredSource":true,"nativeInventedCallable":true,"originalOwnedCallRoutesRetained":true,"written":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}

/// Render admitted structured JSON computation using exact typed source
/// conditions, original owned call routes, and recursive data composition.
/// Independent source re-link remains necessary: unsupported semantics are
/// refused rather than silently replaced or delegated.
fn structural_json(e:&Emitter,node:&Value,bool_calls:&BTreeSet<String>,value_calls:&BTreeSet<String>,depth:usize)->Result<String,String>{
 if depth>256{return Err("E_RESOURCE: native structural Rust JSON stack".into());}let op=nonempty(node,"op")?;
 Ok(match op.as_str(){
  "const"|"input"|"var"=>e.value(node,depth)?,
  "record"=>format!("::serde_json::json!({{{}}})",node["fields"].as_object().ok_or("E_SCOPE: structural Rust JSON record fields")?.iter().map(|(k,v)|Ok(format!("{k:?}: {}",structural_json(e,v,bool_calls,value_calls,depth+1)?))).collect::<Result<Vec<_>,String>>()?.join(", ")),
  "array"=>format!("::serde_json::json!([{}])",node["items"].as_array().ok_or("E_SCOPE: structural Rust JSON array items")?.iter().map(|v|structural_json(e,v,bool_calls,value_calls,depth+1)).collect::<Result<Vec<_>,_>>()?.join(", ")),
  "if"=>format!("(if {} {{ {} }} else {{ {} }})",invented_bool(e,&node["condition"],bool_calls,depth+1)?,structural_json(e,&node["then"],bool_calls,value_calls,depth+1)?,structural_json(e,&node["else"],bool_calls,value_calls,depth+1)?),
  "and"|"or"|"not"|"compare"=>format!("::serde_json::json!({})",invented_bool(e,node,bool_calls,depth+1)?),
  "call"=>{let name=nonempty(node,"name")?;if bool_calls.contains(&name){format!("::serde_json::json!({})",invented_bool(e,node,bool_calls,depth+1)?)}else{
   if !value_calls.contains(&name){return Err("E_UNSUPPORTED: structural Rust JSON owned callable return not witnessed".into());}
   let types=e.functions.get(&name).ok_or("E_SCOPE: structural Rust JSON owned callable signature")?;let args=node["args"].as_array().filter(|v|v.len()==types.len()).ok_or("E_SCOPE: structural Rust JSON owned callable arity")?;let route=e.call_names.get(&name).ok_or("E_SCOPE: structural Rust JSON owned callable route")?;
   format!("{route}({})",args.iter().zip(types).map(|(arg,ty)|match ty{Projection::Bool=>invented_bool(e,arg,bool_calls,depth+1),Projection::Value=>structural_json(e,arg,bool_calls,value_calls,depth+1),_=>e.argument(arg,*ty,depth+1)}).collect::<Result<Vec<_>,_>>()?.join(", "))}},
  _=>return Err(format!("E_UNSUPPORTED: native structural Rust JSON expression {op}"))})
}
/// Reconstruct a structurally invented expression rooted at an exact original
/// Rust declaration, including JSON representations and original owned calls.
/// Unlike token mutation this admits new expression trees, with no silent
/// change to original signatures. The caller independently re-links all
/// source and must compare the exact frozen semantic program.
pub(super) fn structural_root_patch(snapshot:&Value,original:&Value,program:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let b=&original["originalEntryBinding"];let output=b["returnProjection"].as_str().ok_or("E_SCOPE: structural Rust original result projection")?;if !matches!(output,"boolean"|"json")||original["program"]["functions"]!=program["functions"]{return Err("E_UNSUPPORTED: structural Rust original declaration result or owned closure profile".into());}
 let path=nonempty(b,"sourcePath")?;let sha=nonempty(b,"sourceSha256")?;let entry=nonempty(b,"entry")?;let source=original_unit(snapshot,&path,&sha)?;let parameters=original_signature(source,&entry)?.into_iter().collect();
 let mut functions=BTreeMap::new();let mut call_names=BTreeMap::new();let mut bool_calls=BTreeSet::new();let mut value_calls=BTreeSet::new();let mut routes=BTreeMap::<String,BTreeSet<String>>::new();
 for edge in original["dependencyRoutes"].as_array().into_iter().flatten(){if edge["fromModule"]==b["module"]&&edge["fromSymbol"]==entry{routes.entry(nonempty(edge,"qualifiedSymbol")?).or_default().insert(nonempty(edge,"originalCall")?);}}
 for symbol in original["resolvedSymbols"].as_array().into_iter().flatten(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native structural Rust original callable context".into());}let id=nonempty(symbol,"qualifiedSymbol")?;if program["functions"].get(&id).is_none(){continue;}
  let name=nonempty(symbol,"symbol")?;let call=if original["singleModuleProfile"]==true&&symbol["path"]==path&&!symbol["module"].is_string(){name.clone()}else{let Some(r)=routes.get(&id).filter(|r|r.len()==1)else{continue;};r.iter().next().unwrap().clone()};
  let route=syn::parse_str::<syn::Path>(&call).map_err(|_|"E_SCOPE: structural Rust exact original callable path syntax")?;if route.segments.iter().any(|v|!v.arguments.is_empty()){return Err("E_UNSUPPORTED: structural Rust generic original call path".into());}
  let unit=original_unit(snapshot,&nonempty(symbol,"path")?,&nonempty(symbol,"sourceSha256")?)?;let result=exact_return_projection(unit,&name,cancel)?;match result{"boolean"=>{bool_calls.insert(id.clone());},"json"=>{value_calls.insert(id.clone());},_=>continue};functions.insert(id.clone(),original_signature(unit,&name)?.into_iter().map(|(_,ty)|ty).collect());call_names.insert(id,call);
 }
 let e=Emitter{parameters,functions,call_names,lexical:BTreeMap::new(),next_local:0};let expression=if output=="boolean"{invented_bool(&e,&program["body"],&bool_calls,0)?}else{structural_json(&e,&program["body"],&bool_calls,&value_calls,0)?};
 let start=b["bodyStartByte"].as_u64().ok_or("E_SOURCE: Rust original body start")? as usize;let end=b["bodyEndByte"].as_u64().ok_or("E_SOURCE: Rust original body end")? as usize;let before=source.get(start..end).ok_or("E_SCOPE: Rust original exact source body")?;if b["originalBody"]!=before{return Err("E_INTEGRITY: Rust structural source span changed".into());}
 let body=format!("{{\n    {expression}\n}}");let replacement=format!("{}{}{}",&source[..start],body,&source[end..]);
 Ok(json!({"schema":"asterion.control.rust-structural-source-proposal/1","state":"source-proposed","sourcePath":path,"entry":entry,"language":"rust","beforeSha256":sha,"afterSha256":raw_digest(&replacement),"replacementSource":replacement,"patch":{"startByte":start,"endByte":end,"before":before,"after":body},"nativeAuthoredSource":true,"nativeStructuralRootReconstruction":true,"nativeStructuralBooleanReconstruction":output=="boolean","nativeStructuralValueReconstruction":output=="json","originalEntrySignaturePreserved":true,"originalOwnedHelpersPreserved":true,"originalOwnedCallRoutesRetained":true,"written":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
