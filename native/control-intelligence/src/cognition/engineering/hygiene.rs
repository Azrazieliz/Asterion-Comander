//! General capture-avoidance construction over actual WP09 constructor data.
//! The algorithm is an externally developed native compiler mechanism. Its
//! output is an ordinary executable program, not a trusted qualification.
use super::{analysis,digest,required};
use serde_json::{json,Value};
use std::collections::BTreeMap;
fn c(v:Value)->Value{json!({"op":"const","value":v})}
fn v(name:&str)->Value{json!({"op":"var","name":name})}
fn get(value:Value,path:&str,default:Value)->Value{json!({"op":"get","value":value,"path":path,"default":c(default)})}
fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"args":[a,b]})}
fn length(value:Value)->Value{json!({"op":"length","value":value})}
fn kind(value:Value,name:&str)->Value{json!({"op":"get","value":{"op":"match","value":value,"pattern":{"$var":"subject","$type":name}},"path":"/matched"})}
fn branch(condition:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":condition,"then":yes,"else":no})}
fn call(name:&str,args:Vec<Value>)->Value{json!({"op":"call","name":name,"args":args})}
fn concat(args:Vec<Value>)->Value{json!({"op":"concat","args":args})}
fn fold(value:Value,initial:Value,body:Value)->Value{json!({"op":"fold","value":value,"initial":initial,"itemName":"element","indexName":"ordinal","accumulatorName":"acc","body":body})}
fn binding(name:&str,value:Value)->Value{json!({"name":name,"value":value})}
fn effective_name(value:Value,path:&str,default:&str)->Value{
    let raw=get(value,path,Value::Null);branch(kind(raw.clone(),"string"),raw,c(json!(default)))
}
fn collection_body(value:Value)->Value{
    branch(cmp("eq",get(value.clone(),"/op",Value::Null),c(json!("group"))),get(value.clone(),"/key",Value::Null),get(value,"/body",Value::Null))
}
pub(crate) fn propose(request:&Value)->Result<Value,String>{
    let original=required(request,"original")?;analysis::pure_closed(original)?;
    let candidate=request.get("candidate").and_then(|v|v.get("program")).or_else(||request.get("program")).ok_or("E_INPUT: constructor candidate program")?;
    analysis::pure_closed(candidate)?;
    let mut functions:BTreeMap<String,Value>=serde_json::from_value(candidate.get("functions").cloned().unwrap_or_else(||json!({}))).map_err(|e|e.to_string())?;
    if let Some(prior)=original["functions"].as_object(){for(name,body)in prior{
        if functions.insert(name.clone(),body.clone()).is_some_and(|p|p!=*body){return Err("E_DEPENDENCY: original constructor function changed".into());}
    }}
    let mut index=0u64;let(reads,fresh)=loop{
        let a=format!("control.hygiene.variable-reads.{index}");let b=format!("control.hygiene.fresh-name.{index}");
        if !functions.contains_key(&a)&&!functions.contains_key(&b){break(a,b);}index=index.checked_add(1).ok_or("E_RESOURCE: helper identity extent")?;
    };
    let arrays=fold(v("node"),c(json!([])),concat(vec![v("acc"),call(&reads,vec![v("element")])]));
    let pattern=json!({"op":"and","items":[cmp("eq",get(v("node"),"/op",Value::Null),c(json!("match"))),cmp("eq",v("element"),c(json!("pattern")))]});
    let objects=fold(json!({"op":"keys","value":v("node")}),c(json!([])),branch(pattern,v("acc"),concat(vec![v("acc"),call(&reads,vec![json!({"op":"at","value":v("node"),"key":v("element")})])])));
    let object_body=branch(cmp("eq",get(v("node"),"/op",Value::Null),c(json!("const"))),c(json!([])),
        branch(cmp("eq",get(v("node"),"/op",Value::Null),c(json!("var"))),
            branch(kind(get(v("node"),"/name",Value::Null),"string"),json!({"op":"array","items":[get(v("node"),"/name",Value::Null)]}),c(json!([]))),objects));
    functions.insert(reads.clone(),json!({"parameters":["node"],"body":branch(kind(v("node"),"object"),object_body,branch(kind(v("node"),"array"),arrays,c(json!([]))))}));
    let max_width=fold(v("names"),c(json!(0)),branch(json!({"op":"compare","operator":"gt","numeric":"exact-real","args":[length(v("element")),v("acc")]}),length(v("element")),v("acc")));
    // Growth doubles the represented name instead of repeatedly copying a
    // one-character extension. It has no source-level iteration ceiling and
    // needs logarithmically many calls, including from the empty identifier.
    let fresh_body=branch(json!({"op":"compare","operator":"gt","numeric":"exact-real","args":[length(v("prefix")),max_width]}),v("prefix"),
        call(&fresh,vec![concat(vec![v("prefix"),v("prefix"),c(json!("_"))]),v("names")]));
    functions.insert(fresh.clone(),json!({"parameters":["prefix","names"],"body":fresh_body}));
    let names=concat(vec![call(&reads,vec![collection_body(v("original"))]),json!({"op":"array","items":[effective_name(v("made"),"/itemName","item"),effective_name(v("made"),"/accumulatorName","acc")]})]);
    let safe=branch(cmp("in",v("newOrdinal"),v("reads")),json!({"op":"merge","replace":true,"args":[v("made"),
        {"op":"record","fields":{"indexName":call(&fresh,vec![v("newOrdinal"),v("reads")])}}]}),v("made"));
    let supported=json!({"op":"and","items":[cmp("in",get(v("made"),"/op",Value::Null),c(json!(["map","filter","fold","group"]))),
        cmp("eq",get(v("original"),"/op",Value::Null),get(v("made"),"/op",Value::Null)),
        cmp("eq",collection_body(v("original")),collection_body(v("made"))),
        cmp("ne",effective_name(v("original"),"/indexName","index"),v("newOrdinal"))]});
    let body=json!({"op":"let","bindings":[binding("original",original["body"].clone()),binding("made",candidate["body"].clone()),
        binding("newOrdinal",get(v("made"),"/indexName",Value::Null))],"body":branch(json!({"op":"and","items":[kind(v("newOrdinal"),"string"),supported]}),
            json!({"op":"let","bindings":[binding("reads",names)],"body":safe}),v("made"))});
    let mut proposal=candidate.clone();proposal["body"]=body;proposal["functions"]=json!(functions);analysis::pure_closed(&proposal)?;
    Ok(json!({"state":"proposed","program":proposal,"programDigest":digest("control.engineering.source",&proposal)?,
        "sourceRoot":format!("native-capture-avoidance:{}:{}",digest("control.engineering.hygiene-mechanism",&json!(include_str!("hygiene.rs")))?,digest("control.engineering.source",candidate)?),
        "mechanismOrigin":"externally-developed generic native compiler semantics; no target function name or corrected Python source supplied",
        "originalProgramDigest":digest("control.engineering.source",original)?,"predecessorProgramDigest":digest("control.engineering.source",candidate)?,
        "predecessorTrainingRoots":request.get("candidate").and_then(|v|v.get("trainingRoots")).cloned().unwrap_or_else(||json!([])),
        "freshnessArgument":"new identifier length exceeds every collected variable-read name and effective sibling binding name; literals and match patterns are opaque; conservative read set contains lexical free-variable reads",
        "scope":"changed explicit collection ordinal binding with retained original body; pre-existing ordinal semantics are retained; behavior and retention must be independently checked",
        "independentQualification":false,"activationAuthorized":false,"nativeAuthoredProgram":true}))
}
