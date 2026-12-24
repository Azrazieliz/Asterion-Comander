//! A compiler bridge for pure Python JSON constructor functions. CPython's
//! parser supplies syntax only; native code resolves dependencies, lexical
//! parameters, conditionals, structured values and source reconstruction.
//! No Python execution, file access or model is used here.
use super::{analysis, digest, nonempty, required};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn raw_digest(source:&str)->String{format!("{:x}",Sha256::digest(source.as_bytes()))}
pub(super) fn kind(node:&Value)->&str{node["_type"].as_str().unwrap_or("")}
pub(super) fn name(value:&Value)->Result<String,String>{
    let name=value.as_str().ok_or("E_TYPE: Python identifier")?;let mut chars=name.chars();
    if !chars.next().is_some_and(|c|c=='_'||c.is_alphabetic())||!chars.all(|c|c=='_'||c.is_alphanumeric())||
        ["False","None","True","and","as","assert","async","await","break","class","continue","def","del","elif","else","except","finally","for","from","global","if","import","in","is","lambda","nonlocal","not","or","pass","raise","return","try","while","with","yield"].contains(&name){
        return Err("E_SYNTAX: supported Python identifier".into());
    }Ok(name.into())
}
pub(super) fn offset(source:&str,line:&Value,column:&Value)->Result<usize,String>{
    let line=line.as_u64().filter(|n|*n>0).ok_or("E_SOURCE: Python line span")? as usize;
    let column=column.as_u64().ok_or("E_SOURCE: Python byte column")? as usize;
    let starts=super::python_syntax::line_starts(source);
    let start=*starts.get(line-1).ok_or("E_SOURCE: Python span outside original bytes")?;
    let limit=starts.get(line).copied().unwrap_or(source.len());
    start.checked_add(column).filter(|n|*n<=limit&&source.is_char_boundary(*n))
        .ok_or("E_SOURCE: exact UTF-8 byte column".into())
}
pub(crate) fn import(request:&Value)->Result<Value,String>{
    if request.get("definitions").is_some() {
        return super::python_frontend::import(request);
    }
    let source=required(request,"source")?.as_str().ok_or("E_TYPE: exact original Python source")?;
    let definitions=super::python_syntax::definitions(source,request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20))?;
    let mut native=request.clone();
    native["definitions"]=definitions;
    let mut imported=super::python_frontend::import(&native)?;
    imported["binding"]["parserAuthority"]=json!("native RustPython syntax from exact supplied bytes; native semantic lowering");
    imported["binding"]["sourceAstDerivedFromOriginalBytes"]=json!(true);
    Ok(imported)
}

pub(crate) fn literal(value:&Value)->Result<String,String>{
    Ok(match value{
        Value::Null=>"None".into(),Value::Bool(b)=>if *b{"True"}else{"False"}.into(),Value::Number(n)=>n.to_string(),Value::String(s)=>serde_json::to_string(s).map_err(|e|e.to_string())?,
        Value::Array(values)=>format!("[{}]",values.iter().map(literal).collect::<Result<Vec<_>,_>>()?.join(", ")),
        Value::Object(values)=>format!("{{{}}}",values.iter().map(|(k,v)|Ok(format!("{}: {}",literal(&json!(k))?,literal(v)?))).collect::<Result<Vec<_>,String>>()?.join(", ")),
    })
}
fn render(node:&Value,parameters:&BTreeSet<String>,scope:&BTreeMap<String,String>,functions:&Value,stack:&mut BTreeSet<String>,depth:usize)->Result<String,String>{
    if depth>256{return Err("E_RESOURCE: native Python expression reconstruction stack".into());}
    let child=|key:&str,stack:&mut BTreeSet<String>|render(&node[key],parameters,scope,functions,stack,depth+1);
    Ok(match node["op"].as_str().unwrap_or(""){
        "const"=>literal(&node["value"])?,
        "input"=>{
            let pointer=node["path"].as_str().unwrap_or("");
            let id=pointer.strip_prefix('/').filter(|v|!v.contains('/')).ok_or("E_UNSUPPORTED: Python reconstruction requires named input parameters")?.replace("~1","/").replace("~0","~");
            if !parameters.contains(&id){return Err("E_SCOPE: reconstructed input is not an original function parameter".into());}name(&json!(id))?
        },
        "var"=>{let id=nonempty(node,"name")?;scope.get(&id).cloned().ok_or("E_SCOPE: reconstructed lexical parameter")?},
        "record"=>format!("{{{}}}",node["fields"].as_object().ok_or("E_TYPE: reconstructed record")?.iter().map(|(k,v)|
            Ok(format!("{}: {}",literal(&json!(k))?,render(v,parameters,scope,functions,stack,depth+1)?))).collect::<Result<Vec<_>,String>>()?.join(", ")),
        "array"=>format!("[{}]",node["items"].as_array().ok_or("E_TYPE: reconstructed list")?.iter().map(|v|render(v,parameters,scope,functions,stack,depth+1)).collect::<Result<Vec<_>,_>>()?.join(", ")),
        "merge"=>{if node["replace"]!=true{return Err("E_UNSUPPORTED: Python dict reconstruction requires explicit replacement semantics".into());}
            format!("{{{}}}",node["args"].as_array().ok_or("E_TYPE: reconstructed dictionary composition")?.iter().map(|v|
                Ok(format!("**({})",render(v,parameters,scope,functions,stack,depth+1)?))).collect::<Result<Vec<_>,String>>()?.join(", "))},
        "if"=>format!("({} if {} else {})",child("then",stack)?,child("condition",stack)?,child("else",stack)?),
        "compare"=>{
            let args=node["args"].as_array().filter(|a|a.len()==2).ok_or("E_TYPE: reconstructed comparison")?;
            let op=match node["operator"].as_str().unwrap_or(""){"eq"=>"==","ne"=>"!=","lt"=>"<","le"=>"<=","gt"=>">","ge"=>">=","in"=>"in",_=>return Err("E_UNSUPPORTED: reconstructed comparator".into())};
            format!("({} {op} {})",render(&args[0],parameters,scope,functions,stack,depth+1)?,render(&args[1],parameters,scope,functions,stack,depth+1)?)},
        "and"|"or"=>{
            let op=node["op"].as_str().unwrap();let values=node["items"].as_array().ok_or("E_TYPE: reconstructed boolean composition")?;
            if values.is_empty(){if op=="and"{"True".into()}else{"False".into()}}else{format!("({})",values.iter().map(|v|render(v,parameters,scope,functions,stack,depth+1)).collect::<Result<Vec<_>,_>>()?.join(&format!(" {op} ")))}}
        "not"=>format!("(not {})",child("value",stack)?),"at"=>format!("({})[{}]",child("value",stack)?,child("key",stack)?),"length"=>format!("len({})",child("value",stack)?),
        "call"=>{
            let id=nonempty(node,"name")?;if !stack.insert(id.clone()){return Err("E_UNSUPPORTED: recursive source reconstruction requires an admitted definition block".into());}
            let f=functions.get(&id).ok_or("E_DEPENDENCY: reconstructed function body unavailable")?;
            let names=f["parameters"].as_array().ok_or("E_TYPE: reconstructed function parameters")?;
            let args=node["args"].as_array().filter(|a|a.len()==names.len()).ok_or("E_TYPE: reconstructed owned call arity")?;
            let mut local=BTreeMap::new();for(n,a)in names.iter().zip(args){local.insert(name(n)?,format!("({})",render(a,parameters,scope,functions,stack,depth+1)?));}
            let result=render(&f["body"],parameters,&local,functions,stack,depth+1)?;stack.remove(&id);result},
        other=>return Err(format!("E_UNSUPPORTED: Python reconstruction has no verified spelling for {other}")),
    })
}

#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
struct ScalarEdit{path:String,before:String,after:String}
/// Native scalar substitutions must correspond to exact source spelling. An
/// unrelated SSA rewrite, synthesized truth test or fabricated call cannot
/// be mistaken for an original source edit: the independently reparsed
/// changed source must lower to the complete intended native program.
fn minimal_differences(a:&Value,b:&Value,path:&str,out:&mut Vec<ScalarEdit>)->bool{
    if a==b{return true;}
    match(a,b){
        (Value::Object(a),Value::Object(b)) if a.len()==b.len()&&a.keys().eq(b.keys())=>{
            for(k,v)in a{let other=&b[k];if v==other{continue;}
                let site=format!("{}/{}",path,k.replace('~',"~0").replace('/',"~1"));
                let op=a.get("op").and_then(Value::as_str);
                let pair=match(k.as_str(),op){
                    ("operator",Some("compare"))=>{
                        let token=|v:&Value|match v.as_str()?{"eq"=>Some("=="),"ne"=>Some("!="),"lt"=>Some("<"),"le"=>Some("<="),"gt"=>Some(">"),"ge"=>Some(">="),_=>None};token(v).zip(token(other))
                    },
                    ("operator",Some("integer"))=>{
                        let token=|v:&Value|match v.as_str()?{"add"=>Some("+"),"sub"=>Some("-"),"mul"=>Some("*"),"div"=>Some("//"),"rem"=>Some("%"),_=>None};token(v).zip(token(other))
                    },
                    ("value",Some("const"))=>{let token=|v:&Value|v.as_bool().map(|b|if b{"True"}else{"False"});token(v).zip(token(other))},
                    _=>None,
                };
                if let Some((before,after))=pair{out.push(ScalarEdit{path:site,before:before.into(),after:after.into()});}
                else if !minimal_differences(v,other,&site,out){return false;}
            }true
        },
        (Value::Array(a),Value::Array(b)) if a.len()==b.len()=>a.iter().zip(b).enumerate().all(|(i,(x,y))|minimal_differences(x,y,&format!("{path}/{i}"),out)),
        _=>false,
    }
}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]struct TokenSite{start:usize,end:usize,spelling:String}
fn between_operator(source:&str,left:&Value,right:&Value,spelling:&str,sites:&mut Vec<TokenSite>)->Result<(),String>{
    let a=offset(source,&left["end_lineno"],&left["end_col_offset"])?;let b=offset(source,&right["lineno"],&right["col_offset"])?;
    let region=source.get(a..b).ok_or("E_SOURCE: Python original operand spans overlap")?;
    let operator_char=|c:char|matches!(c,'='|'<'|'>'|'!'|'+'|'-'|'*'|'/'|'%'|'&'|'|'|'^'|'~');
    for (i,_) in region.match_indices(spelling){let end=i+spelling.len();
        if region[..i].chars().next_back().is_some_and(operator_char)||region[end..].chars().next().is_some_and(operator_char){continue;}
        sites.push(TokenSite{start:a+i,end:a+end,spelling:spelling.into()});
    }Ok(())
}
fn source_token_sites(source:&str,node:&Value,sites:&mut Vec<TokenSite>,depth:usize)->Result<(),String>{
    if depth>256{return Err("E_RESOURCE: original Python source token mapping nesting".into());}
    match kind(node){
        "Compare"=>{let ops=node["ops"].as_array().ok_or("E_SOURCE: original comparison operators")?;let rights=node["comparators"].as_array().filter(|v|v.len()==ops.len()).ok_or("E_SOURCE: original comparison operands")?;
            let mut left=&node["left"];for(op,right)in ops.iter().zip(rights){if let Some(token)=match kind(op){"Eq"=>Some("=="),"NotEq"=>Some("!="),"Lt"=>Some("<"),"LtE"=>Some("<="),"Gt"=>Some(">"),"GtE"=>Some(">="),_=>None}{between_operator(source,left,right,token,sites)?;}left=right;}
        },
        "BinOp"=>if let Some(token)=match kind(&node["op"]){"Add"=>Some("+"),"Sub"=>Some("-"),"Mult"=>Some("*"),"FloorDiv"=>Some("//"),"Mod"=>Some("%"),_=>None}{between_operator(source,&node["left"],&node["right"],token,sites)?;},
        "Constant"=>if let Some(value)=node["value"].as_bool(){let start=offset(source,&node["lineno"],&node["col_offset"])?;let end=offset(source,&node["end_lineno"],&node["end_col_offset"])?;let spelling=if value{"True"}else{"False"};if source.get(start..end)==Some(spelling){sites.push(TokenSite{start,end,spelling:spelling.into()});}},
        _=>{},
    }
    match node{Value::Array(v)=>for n in v{source_token_sites(source,n,sites,depth+1)?;},Value::Object(v)=>for (k,n) in v{if !matches!(k.as_str(),"annotation"|"returns"|"decorator_list"|"type_params"){source_token_sites(source,n,sites,depth+1)?;}},_=>{}}
    Ok(())
}
/// Source-proven repair hypotheses take precedence over synthetic native IR
/// substitutions. Reparse each actual source token spelling, then derive the
/// exact native scalar changes from the resulting program. This is general
/// source opportunity discovery, not a requirement-specific repair template.
/// Returns bounded complete chains, independently executable by the ordinary
/// repair assessor; omitted opportunities remain in its generic frontier.
pub(super) fn source_token_frontier(snapshot:&Value,linked:&Value,c:&std::sync::atomic::AtomicBool)->Result<Vec<Vec<Value>>,String>{
    use std::sync::atomic::Ordering;
    let binding=&linked["originalEntryBinding"];let Some(entry)=binding["entry"].as_str()else{return Ok(vec![]);};
    if binding["schema"]!="asterion.control.python-source-binding/1"{return Ok(vec![]);}
    let path=&binding["sourcePath"];let Some(source)=snapshot["files"].as_array().into_iter().flatten().find(|f|f["path"]==*path).and_then(|f|f["source"].as_str())else{return Ok(vec![]);};
    if binding["sourceSha256"]!=raw_digest(source){return Err("E_REVISION: original Python source changed before token frontier".into());}
    let original=&linked["program"];
    let direct=match import(&json!({"entry":entry,"sourcePath":path,"source":source,"grant":{"memoryBytes":64<<20}})){Ok(v)=>v,Err(_)=>return Ok(vec![])};
    if direct["binding"]["programDigest"]!=linked["programDigest"]||direct["program"]!=*original{return Ok(vec![]);}
    let defs=match super::python_syntax::definitions(source,64<<20){Ok(v)=>v,Err(_)=>return Ok(vec![])};
    let Some(definition)=defs.get(entry)else{return Ok(vec![]);};let mut sites=Vec::new();
    if source_token_sites(source,&definition["body"],&mut sites,0).is_err(){return Ok(vec![]);}
    let lo=binding["expressionStartByte"].as_u64().unwrap_or(u64::MAX)as usize;let hi=binding["expressionEndByte"].as_u64().unwrap_or(0)as usize;
    sites.retain(|v|v.start>=lo&&v.end<=hi);sites.sort();sites.dedup();
    let alternatives=|token:&str|->&'static[&'static str]{match token{
        ">"=>&[">=","<","<=","==","!="],">="=>&[">","<=","<","==","!="],"<"=>&["<=",">",">=","==","!="],"<="=>&["<",">=",">","==","!="],
        "=="=>&["!=",">=","<=",">","<"],"!="=>&["==",">","<",">=","<="],
        "+"=>&["-","*","//","%"],"-"=>&["+","*","//","%"],"*"=>&["//","+","-","%"],"//"=>&["*","%","+","-"],"%"=>&["//","*","+","-"],
        "True"=>&["False"],"False"=>&["True"],_=>&[]}};
    let mut chains=vec![];let mut seen=BTreeSet::new();let mut attempted=0usize;
    // Examine closest scalar boundaries across all actual sites before
    // widening the source edit distance. A finite renewable generic frontier
    // remains intact; this bounded ordering aid is not a completeness claim.
    'rank: for rank in 0..5 {for site in &sites {
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: source-proven Python repair frontier".into());}
        let Some(token)=alternatives(&site.spelling).get(rank)else{continue;};if attempted>=128{break 'rank;}attempted+=1;
        let mut source_new=source.to_owned();source_new.replace_range(site.start..site.end,token);
        let changed=match import(&json!({"entry":entry,"sourcePath":path,"source":source_new,"grant":{"memoryBytes":64<<20}})){Ok(v)=>v,Err(_)=>continue};
        let mut differences=vec![];if !minimal_differences(original,&changed["program"],"",&mut differences)||differences.is_empty(){continue;}
        let Some(program_id)=changed["binding"]["programDigest"].as_str()else{continue;};if !seen.insert(program_id.to_owned()){continue;}
        let mut chain=vec![];for diff in differences {
            let Some((parent,field))=diff.path.rsplit_once('/')else{chain.clear();break;};
            let Some(before)=original.pointer(&diff.path)else{chain.clear();break;};
            let Some(after)=changed["program"].pointer(&diff.path)else{chain.clear();break;};
            chain.push(json!({"path":parent,"field":field,"before":before,"after":after,"sourceNodeOperation":"exact-python-source-token-reparse","sourceTokenWitness":{"sourcePath":path,"startByte":site.start,"endByte":site.end,"before":site.spelling,"after":token,"candidateNativeProgramDigest":program_id,"sourceReparsedWithoutExecution":true},"sourceProgramDerived":true}));
        }
        if !chain.is_empty(){chains.push(chain);}
    }}
    Ok(chains)
}
fn emit_exact_tokens(binding:&Value,source:&str,program:&Value)->Result<Option<Value>,String>{
    let entry=match binding["entry"].as_str(){Some(v)=>v,None=>return Ok(None)};
    let target=binding["sourcePath"].clone();
    let original=match import(&json!({"entry":entry,"sourcePath":target,"source":source,"grant":{"memoryBytes":64<<20}})){Ok(v)=>v,Err(_)=>return Ok(None)};
    // Native source identity must actually match the original repository
    // lowering. Cross-module dependencies which cannot be reimported here
    // are not guessed; they retain the generic existing reconstruction path.
    if original["binding"]["programDigest"]!=binding["programDigest"]{return Ok(None);}
    let mut differences=Vec::new();if !minimal_differences(&original["program"],program,"",&mut differences)||differences.is_empty(){return Ok(None);}
    let defs=match super::python_syntax::definitions(source,64<<20){Ok(v)=>v,Err(_)=>return Ok(None)};
    let Some(definition)=defs.get(entry)else{return Ok(None);};let mut sites=Vec::new();if source_token_sites(source,&definition["body"],&mut sites,0).is_err(){return Ok(None);}
    let lo=binding["expressionStartByte"].as_u64().unwrap_or(u64::MAX)as usize;let hi=binding["expressionEndByte"].as_u64().unwrap_or(0)as usize;
    sites.retain(|v|v.start>=lo&&v.end<=hi);sites.sort();sites.dedup();
    // Enumerate source candidate bindings only where the actual spelling
    // agrees, never mutate an inferred synthetic helper. If exploration
    // exceeds its bounded local token opportunity, the generic source
    // reconstruction is still available; no partial match is accepted.
    let options=differences.iter().map(|edit|sites.iter().filter(|s|s.spelling==edit.before).cloned().collect::<Vec<_>>()).collect::<Vec<_>>();
    if options.iter().any(Vec::is_empty){return Ok(None);}
    let combinations=options.iter().try_fold(1usize,|n,v|n.checked_mul(v.len()));if combinations.is_none_or(|n|n>256){return Ok(None);}
    let intended=digest("control.engineering.source",program)?;let mut identities=BTreeMap::<String,Vec<(TokenSite,ScalarEdit)>>::new();
    let mut pending=vec![(0usize,Vec::<(TokenSite,ScalarEdit)>::new())];while let Some((at,chosen))=pending.pop(){
        if at<differences.len(){for site in &options[at]{if chosen.iter().any(|(s,_)|s.start<site.end&&site.start<s.end){continue;}let mut next=chosen.clone();next.push((site.clone(),differences[at].clone()));pending.push((at+1,next));}continue;}
        let mut chosen=chosen;chosen.sort_by_key(|(site,_)|site.start);let mut replacement=source.to_owned();
        for (site,edit) in chosen.iter().rev(){replacement.replace_range(site.start..site.end,&edit.after);}
        if identities.contains_key(&replacement){continue;}
        if let Ok(relinked)=import(&json!({"entry":entry,"sourcePath":target,"source":replacement,"grant":{"memoryBytes":64<<20}})){
            if relinked["binding"]["programDigest"]==intended{identities.insert(replacement,chosen);if identities.len()>1{return Ok(None);}}
        }
    }
    let Some((replacement,edits))=identities.into_iter().next()else{return Ok(None);};
    let patches=edits.iter().map(|(site,edit)|json!({"startByte":site.start,"endByte":site.end,"before":site.spelling,"after":edit.after,"semanticFieldPath":edit.path})).collect::<Vec<_>>();
    let start=edits.first().unwrap().0.start;let end=edits.last().unwrap().0.end;let mut segment=source[start..end].to_owned();for(site,edit)in edits.iter().rev(){segment.replace_range(site.start-start..site.end-start,&edit.after);}
    Ok(Some(json!({"state":"source-proposed","language":"python","sourcePath":binding["sourcePath"],"entry":binding["entry"],"beforeSha256":raw_digest(source),"afterSha256":raw_digest(&replacement),"replacementSource":replacement,"patch":{"startByte":start,"endByte":end,"before":&source[start..end],"after":segment},"nativeAuthoredSource":true,"minimalSourceTokenEdits":true,"tokenPatches":patches,"minimalSourceIndependentNativeReparseExactProgram":true,"programDigest":intended,"written":false,"publicationAuthorized":false,"sourceConstruction":{"targetSpecificExpressions":"native typed scalar edit reconstructed at exact original Python source token sites","genericRuntimePrelude":"not required","targetCorrectionTemplateSupplied":false},"generalPythonEngineeringQualified":false})))
}
pub(crate) fn emit(request:&Value)->Result<Value,String>{
    let source=required(request,"source")?.as_str().ok_or("E_TYPE: exact original Python source")?;let binding=required(request,"binding")?;
    if binding["schema"]!="asterion.control.python-source-binding/1"||binding["sourceSha256"]!=raw_digest(source){return Err("E_REVISION: original Python source changed since semantic import".into());}
    let source_program=required(request,"program")?;analysis::pure_closed(source_program)?;
    if let Some(candidate)=emit_exact_tokens(binding,source,source_program)?{return Ok(candidate);}
    if binding["sourceDeclaredExceptionOutcomes"]==true{return Err("E_UNSUPPORTED: exact Python exception reconstruction has not been independently qualified beyond re-parsed minimal source edits; original source remains unchanged".into());}
    let parameters:BTreeSet<String>=serde_json::from_value(binding["parameters"].clone()).map_err(|e|format!("E_TYPE: imported Python signature: {e}"))?;
    let rendered=if binding["signature"]["vararg"].is_string()||binding["signature"]["ellipsisParameters"].as_array().is_some_and(|v|!v.is_empty()){Err("E_UNSUPPORTED: entry signature requires explicit value projection".into())}else{render(&source_program["body"],&parameters,&BTreeMap::new(),&source_program["functions"],&mut BTreeSet::new(),0)};
    let(text,prelude)=match rendered{
        Ok(text)=>(text,String::new()),
        Err(error) if !error.starts_with("E_RESOURCE:")=>super::python_backend::compile(source,binding,source_program)?,
        Err(error)=>return Err(error),
    };
    let text=if binding["replacementKind"]=="function-statements"{format!("return {text}")}else{text};
    let start=binding["expressionStartByte"].as_u64().ok_or("E_SOURCE: expression start")? as usize;let end=binding["expressionEndByte"].as_u64().ok_or("E_SOURCE: expression end")? as usize;
    if start>end||!source.is_char_boundary(start)||!source.is_char_boundary(end)||end>source.len()||binding["originalExpression"]!=source[start..end]{return Err("E_REVISION: exact original Python expression span changed".into());}
    let definition=if prelude.is_empty(){start}else{binding["definitionStartByte"].as_u64().ok_or("E_SOURCE: imported function definition start required for owned helper insertion")? as usize};
    if definition>start||!source.is_char_boundary(definition){return Err("E_SOURCE: exact owned helper insertion point".into());}
    if !prelude.is_empty()&&source[..definition].chars().next_back().is_some_and(|c|c!='\n'){
        return Err("E_UNSUPPORTED: owned helper definitions require an original top-level function".into());
    }
    let mut replacement=String::with_capacity(source.len()-end+start+text.len()+prelude.len());
    replacement.push_str(&source[..definition]);replacement.push_str(&prelude);replacement.push_str(&source[definition..start]);
    replacement.push_str(&text);replacement.push_str(&source[end..]);
    Ok(json!({"state":"source-proposed","language":"python","sourcePath":binding["sourcePath"],"entry":binding["entry"],
        "beforeSha256":raw_digest(source),"afterSha256":raw_digest(&replacement),"replacementSource":replacement,
        "patch":{"startByte":start,"endByte":end,"before":&source[start..end],"after":text},"nativeAuthoredSource":true,
        "helperInsertion":if prelude.is_empty(){Value::Null}else{json!({"startByte":definition,"text":prelude,"origin":"externally developed generic compiler runtime plus native lowering of ordinary WP09 functions and control flow"})},
        "sourceConstruction":{"targetSpecificExpressions":"native compiler lowering of the selected ordinary WP09 candidate",
            "genericRuntimePrelude":if prelude.is_empty(){"not required"}else{"externally developed compiler infrastructure, copied during native emission"},
            "targetCorrectionTemplateSupplied":false},
        "programDigest":digest("control.engineering.source",source_program)?,"retainedSignature":binding["parameters"],"importsAdded":false,
        "written":false,"publicationAuthorized":false,"verificationRequired":["host Python parse/compile","independent behavioral equivalence to constructed program","prior supported behavior retention"],
        "sourceProfile":binding["profile"],"generalPythonEngineeringQualified":false}))
}
