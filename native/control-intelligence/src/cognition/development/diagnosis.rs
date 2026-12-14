//! Frozen developmental comparisons of actual native computation. The existing
//! engineering evaluator remains unchanged and owns candidate execution. These
//! measurements are capability-specific feedback, never evaluator authority.
//! The trusted host authenticates the outer continuation; its digest alone is
//! only an integrity check. No caller-supplied scores or observations are used.
mod quality;
use super::validate_mechanism;
use crate::cognition::engineering::{self, Observation};
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Signed, ToPrimitive, Zero};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::{collections::{BTreeMap, BTreeSet}, str::FromStr, sync::atomic::{AtomicBool, Ordering}};

const DOMAIN: &str = "control.development.comparison-checkpoint";
const SCOPE_DOMAIN: &str = "control.development.comparison-scope";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Criterion {
    id: String,
    kind: String,
    #[serde(default)] actual_pointer: String,
    #[serde(default)] expected_pointer: Option<String>,
    hard: bool,
    #[serde(default)] absolute_tolerance: Option<Value>,
    #[serde(default)] relative_tolerance: Option<Value>,
    #[serde(default)] minimum_gain: Option<Value>,
    #[serde(default)] minimum: Option<Value>,
    #[serde(default)] maximum: Option<Value>,
    #[serde(default)] value_type: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Quality {
    schema: String,
    capability: String,
    #[serde(default)] domain: String,
    criteria: Vec<Criterion>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Downstream {
    consumer: Value,
    input_slot: String,
    // Explicit absence is a frozen experimental intervention, not an inferred
    // replacement for an unsupported or failed producer.
    #[serde(default,skip_serializing_if="Option::is_none",deserialize_with="present_value")] without_value: Option<Value>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Contrast {
    id: String,
    reference: String,
    intervention: String,
    hypothesis: String,
    changed_paths: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Scope {
    baseline: String,
    mechanisms: Vec<Value>,
    cases: Value,
    quality_contract: Quality,
    #[serde(default)] downstream: Option<Downstream>,
    #[serde(default)] contrasts: Vec<Contrast>,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct State {
    schema: String,
    scope: Scope,
    scope_digest: String,
    compiled: Vec<Value>,
    engine: Option<Value>,
    measurements: Vec<Value>,
    assessment: Option<Value>,
    native_steps: u64,
    measurement_work: u64,
    revision: u64,
}

fn digest(domain:&str,v:&Value)->Result<String,String>{engineering::digest(domain,v)}
fn present_value<'de,D:serde::Deserializer<'de>>(d:D)->Result<Option<Value>,D::Error>{Value::deserialize(d).map(Some)}
fn encoded<T:Serialize>(v:&T)->Result<Value,String>{engineering::encode(v)}
fn resident(v:&Value)->Result<u64,String>{engineering::resident_bytes(v)}
fn text<'a>(v:&'a Value,key:&str)->Result<&'a str,String>{
    v[key].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: development {key} must be nonempty text"))
}
fn pointer(path:&str)->Result<(),String>{
    if !path.is_empty()&&!path.starts_with('/') || path.len()>4096 || path.chars().any(char::is_control) {
        return Err("E_TYPE: bounded output JSON pointer required".into());
    }
    let bytes=path.as_bytes();let mut i=0;
    while i<bytes.len(){if bytes[i]==b'~'{
        if i+1==bytes.len()||!matches!(bytes[i+1],b'0'|b'1'){return Err("E_TYPE: malformed JSON pointer escape".into());}
        i+=1;
    }i+=1;}Ok(())
}
fn under(path:&str,parent:&str)->bool{
    path==parent||path.strip_prefix(parent).is_some_and(|tail|tail.starts_with('/'))
}
fn kind(v:&Value)->&'static str{match v{
    Value::Null=>"null",Value::Bool(_)=>"boolean",Value::Number(n)if n.is_i64()||n.is_u64()=>"integer",
    Value::Number(_)=>"number",Value::String(_)=>"string",Value::Array(_)=>"array",Value::Object(_)=>"object",
}}
fn matches_type(v:&Value,t:&str)->bool{t=="any"||kind(v)==t||t=="number"&&v.is_number()}
// Match the admitted symbolic numeric boundary: decimal JSON spelling and
// canonical rational objects retain their exact values. In particular adjacent
// integers beyond 2^53 never become equal through an intermediate binary64.
fn exact_number(v:&Value)->Option<BigRational>{
    if let Some(fields)=v.as_object(){
        if fields.len()!=2||!fields.contains_key("numerator")||!fields.contains_key("denominator"){return None;}
        let numerator=if let Some(n)=v["numerator"].as_i64(){BigInt::from(n)}else{BigInt::from(v["numerator"].as_u64()?)};
        let denominator=v["denominator"].as_u64().filter(|n|*n>0)?;
        return Some(BigRational::new(numerator,BigInt::from(denominator)));
    }
    let text=v.as_number()?.to_string();
    let(mantissa,exponent)=text.split_once(['e','E']).map(|(m,e)|Some((m,e.parse::<i32>().ok()?))).unwrap_or(Some((text.as_str(),0)))?;
    let(whole,fraction)=mantissa.split_once('.').unwrap_or((mantissa,""));
    let numerator=BigInt::from_str(&format!("{whole}{fraction}")).ok()?;
    let power=exponent.checked_sub(i32::try_from(fraction.len()).ok()?)?;
    // Native JSON numbers have finite bounded spelling. This explicit limit
    // also keeps the metric representation bounded if parsing later expands.
    if power.unsigned_abs()>4096{return None;}
    let scale=BigInt::from(10u8).pow(power.unsigned_abs());
    Some(if power>=0{BigRational::from_integer(numerator*scale)}else{BigRational::new(numerator,scale)})
}
fn nonnegative(v:Option<&Value>,positive:bool)->bool{
    v.is_none_or(|n|exact_number(n).is_some_and(|n|if positive{n>BigRational::zero()}else{n>=BigRational::zero()}))
}
fn rational_record(r:&BigRational)->Value{json!({"numerator":r.numer().to_string(),"denominator":r.denom().to_string()})}
fn recorded_ratio(v:&Value)->Option<BigRational>{
    let n=v["numerator"].as_str().filter(|s|s.len()<=4096)?;
    let d=v["denominator"].as_str().filter(|s|s.len()<=4096)?;
    let numerator=BigInt::from_str(n).ok()?;let denominator=BigInt::from_str(d).ok()?;
    if denominator<=BigInt::zero(){return None;}
    Some(BigRational::new(numerator,denominator))
}
fn work_blocker(kind:&str,needed:u64,total:u64)->Value{
    if needed<=total{json!({"kind":"renewable-step-grant","resourceClass":"work","remainingStage":kind})}
    else{json!({"kind":kind,"minimumWork":needed,"resourceClass":"work","requestedSteps":needed})}
}
fn meaning_contract(mechanism:&Value)->Value{
    let mut contract=mechanism["contract"].clone();
    if let Some(fields)=contract.as_object_mut(){fields.remove("inputTypes");}
    contract
}

fn validate_quality(q:&Quality)->Result<(),String>{
    if q.schema!="asterion.control.quality-contract/1"||q.capability.is_empty()||q.criteria.is_empty()
        ||!q.criteria.iter().any(|c|c.hard){return Err("E_EVIDENCE: named capability and at least one hard quality requirement required".into());}
    let mut ids=BTreeSet::new();
    for c in &q.criteria{
        if c.id.is_empty()||!ids.insert(&c.id){return Err("E_TYPE: unique quality dimension identity required".into());}
        pointer(&c.actual_pointer)?;
        if let Some(path)=&c.expected_pointer{pointer(path)?;}
        if !nonnegative(c.absolute_tolerance.as_ref(),false)||!nonnegative(c.relative_tolerance.as_ref(),false)||!nonnegative(c.minimum_gain.as_ref(),true){
            return Err("E_NUMERIC: finite nonnegative tolerances and positive gain required".into());
        }
        if !matches!(c.kind.as_str(),"numeric"|"quantity")&&(c.absolute_tolerance.is_some()||c.relative_tolerance.is_some()||c.minimum_gain.is_some()){
            return Err("E_TYPE: numeric error semantics cannot be attached to a different quality dimension".into());
        }
        if c.kind!="range"&&(c.minimum.is_some()||c.maximum.is_some())||c.kind!="type"&&c.value_type.is_some(){
            return Err("E_TYPE: quality criterion contains unrelated semantics".into());
        }
        match c.kind.as_str(){
            "exact"|"numeric"|"quantity"|"semantic-proof"|"linguistic-fidelity"|"observed-plan"|"spatial-correspondence"|"engineering-regression"=>if c.expected_pointer.is_none(){return Err("E_EVIDENCE: exact frozen expected-output selector required".into());},
            "range"=>{
                if c.expected_pointer.is_some()||c.minimum.is_none()&&c.maximum.is_none()
                    ||c.minimum.as_ref().is_some_and(|n|exact_number(n).is_none())||c.maximum.as_ref().is_some_and(|n|exact_number(n).is_none())
                    ||c.minimum.as_ref().and_then(exact_number).zip(c.maximum.as_ref().and_then(exact_number)).is_some_and(|(lo,hi)|lo>hi){return Err("E_TYPE: ordered finite invariant range required".into());}
            },
            "type"=>if c.expected_pointer.is_some()||!matches!(c.value_type.as_deref(),Some("null"|"boolean"|"integer"|"number"|"string"|"array"|"object")){
                return Err("E_TYPE: concrete output type invariant required".into());
            },
            _=>return Err("E_UNSUPPORTED: this quality contract measures exact values, numerical residuals, ranges and types".into()),
        }
    }Ok(())
}

fn escape(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn differences(a:&Value,b:&Value,path:&str,out:&mut Vec<String>,depth:usize)->Result<(),String>{
    if depth>256{return Err("E_RESOURCE: source control comparison depth".into());}
    if a==b{return Ok(());}
    match (a,b){
        (Value::Object(a),Value::Object(b))=>{
            let keys=a.keys().chain(b.keys()).collect::<BTreeSet<_>>();
            for key in keys{let next=format!("{path}/{}",escape(key));
                match (a.get(key),b.get(key)){(Some(a),Some(b))=>differences(a,b,&next,out,depth+1)?,_=>out.push(next)}
            }
        },
        (Value::Array(a),Value::Array(b))if a.len()==b.len()=>for(i,(a,b))in a.iter().zip(b).enumerate(){differences(a,b,&format!("{path}/{i}"),out,depth+1)?;},
        _=>out.push(path.to_owned()),
    }Ok(())
}
fn computational_projection(m:&Value)->Value{
    json!({"program":m["program"],"contract":m["contract"],"dependencies":m["dependencies"]})
}
fn contrast_changes(scope:&Scope,c:&Contrast)->Result<Vec<String>,String>{
    let find=|id:&str|scope.mechanisms.iter().find(|m|m["id"]==id).ok_or("E_SCOPE: contrast references absent mechanism");
    let a=computational_projection(find(&c.reference)?);let b=computational_projection(find(&c.intervention)?);
    let mut changed=Vec::new();differences(&a,&b,"",&mut changed,0)?;
    if changed.is_empty(){return Err("E_EVIDENCE: controlled intervention has no actual computational difference".into());}
    for path in &c.changed_paths{
        pointer(path)?;
        if !["/program","/contract","/dependencies"].iter().any(|root|under(path,root))
            ||a.pointer(path)==b.pointer(path){return Err("E_SCOPE: frozen control selector must name an actual changed computation or contract".into());}
    }
    if c.changed_paths.is_empty()||changed.iter().any(|path|!c.changed_paths.iter().any(|control|under(path,control))){
        return Err("E_EVIDENCE: intervention changes computation outside its frozen controls".into());
    }Ok(changed)
}

// Functions share the WP09 root input but do not inherit caller lexical scope.
// Namespacing plus explicit extra parameters preserves that exact distinction.
fn rewrite(value:&Value,names:&BTreeMap<String,String>,slot:Option<(&str,&str)>,depth:usize)->Result<Value,String>{
    if depth>256{return Err("E_RESOURCE: downstream composition depth".into());}
    if value["op"]=="const"{return Ok(value.clone());}
    if value["op"]=="input"{
        if let Some((path,binding))=slot{
            let read=value["path"].as_str().unwrap_or("");
            if under(read,path){
                let root=json!({"op":"var","name":binding});
                return Ok(if read==path{root}else{json!({"op":"get","value":root,"path":&read[path.len()..]})});
            }
            if under(path,read){return Err("E_INCOMPATIBLE: downstream consumer reads an ancestor of its replaceable input slot".into());}
        }
        return Ok(value.clone());
    }
    let mut result=match value{
        Value::Array(rows)=>Value::Array(rows.iter().map(|row|rewrite(row,names,slot,depth+1)).collect::<Result<_,_>>()?),
        Value::Object(rows)=>{
            let mut out=Map::new();
            for(key,row)in rows{out.insert(key.clone(),if value["op"]=="match"&&key=="pattern"{row.clone()}else{rewrite(row,names,slot,depth+1)?});}
            Value::Object(out)
        },
        _=>value.clone(),
    };
    if value["op"]=="call"{
        let name=text(value,"name")?;
        result["name"]=json!(names.get(name).ok_or("E_SCOPE: unresolved downstream function")?);
        if let Some((_,binding))=slot{result["args"].as_array_mut().ok_or("E_TYPE: downstream call arguments")?.push(json!({"op":"var","name":binding}));}
    }Ok(result)
}
fn contains_text(v:&Value,text:&str)->bool{match v{
    Value::String(s)=>s==text,Value::Array(rows)=>rows.iter().any(|v|contains_text(v,text)),
    Value::Object(rows)=>rows.iter().any(|(k,v)|k==text||contains_text(v,text)),_=>false,
}}
fn function_map(program:&Value,prefix:&str)->Result<BTreeMap<String,String>,String>{
    let Some(functions)=program.get("functions")else{return Ok(BTreeMap::new());};
    Ok(functions.as_object().ok_or("E_TYPE: downstream function table")?.keys().enumerate()
        .map(|(i,name)|(name.clone(),format!("{prefix}{i}"))).collect())
}
fn append_functions(program:&Value,names:&BTreeMap<String,String>,slot:Option<(&str,&str)>,out:&mut Map<String,Value>)->Result<(),String>{
    for(old,new)in names{
        let source=&program["functions"][old];let mut parameters=source["parameters"].as_array().ok_or("E_TYPE: downstream function parameters")?.clone();
        if let Some((_,binding))=slot{parameters.push(json!(binding));}
        let mut function=source.clone();function["parameters"]=json!(parameters);
        function["body"]=rewrite(&source["body"],names,slot,0)?;out.insert(new.clone(),function);
    }Ok(())
}
fn compose(producer:Option<&Value>,consumer:&Value,slot:&str,absent:Option<&Value>)->Result<Value,String>{
    let p=producer.map(|m|&m["program"]);let c=&consumer["program"];
    for program in p.into_iter().chain(std::iter::once(c)){
        if program["returnTrace"]==true||program.as_object().is_none_or(|fields|fields.keys().any(|key|
            !matches!(key.as_str(),"schema"|"numericPolicy"|"body"|"functions"|"returnTrace"))){
            return Err("E_UNSUPPORTED: downstream import of trace-returning or unknown program envelopes needs explicit output correspondence".into());
        }
    }
    let names=if let Some(p)=p{function_map(p,"development_producer_")?}else{BTreeMap::new()};
    let cnames=function_map(c,"development_consumer_")?;
    let mut suffix=0u64;let binding=loop{
        let name=format!("__development_mechanism_{suffix}");
        if !contains_text(c,&name)&&p.is_none_or(|p|!contains_text(p,&name)){break name;}
        suffix=suffix.checked_add(1).ok_or("E_RESOURCE: downstream binding names")?;
    };
    let mut functions=Map::new();
    let body=if let Some(p)=p{
        append_functions(p,&names,None,&mut functions)?;
        functions.insert("development_producer_entry".into(),json!({"parameters":[],"body":rewrite(&p["body"],&names,None,0)?}));
        json!({"op":"call","name":"development_producer_entry","args":[]})
    }else{json!({"op":"const","value":absent.ok_or("E_SCOPE: explicit absent mechanism value")?})};
    append_functions(c,&cnames,Some((slot,&binding)),&mut functions)?;
    let consumer_body=rewrite(&c["body"],&cnames,Some((slot,&binding)),0)?;
    let checked_body=if let Some(producer)=producer{
        let output_type=text(&producer["contract"],"outputType")?;
        if output_type=="any"{consumer_body}else{
            json!({"op":"assert","code":"development producer output contract",
                "condition":{"op":"get","value":{"op":"match","value":{"op":"var","name":binding},
                    "pattern":{"$var":"checked","$type":output_type}},"path":"/matched"},"value":consumer_body})
        }
    }else{consumer_body};
    let result=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,
        "body":{"op":"let","bindings":[{"name":binding,"value":body}],"body":checked_body}});
    let analysis=engineering::analyze_program(&result,None)?;
    if analysis["pure"]!=true||analysis["lexicallyClosed"]!=true{return Err("E_SCOPE: downstream composition escaped native pure closed computation".into());}
    Ok(result)
}

fn compiled(scope:&Scope)->Result<Vec<Value>,String>{
    validate_quality(&scope.quality_contract)?;
    let cases=engineering::observations(&scope.cases,false)?;
    if !cases.iter().any(|c|c.partition=="evaluation")||!cases.iter().any(|c|c.partition=="retention"){
        return Err("E_EVIDENCE: capability comparison requires evaluation and retention cases".into());
    }
    // This layer measures completed values. Generated-source evaluation remains
    // available through engineering, with its separate constructor obligations.
    if cases.iter().any(|c|c.execution_input.is_some()){
        return Err("E_UNSUPPORTED: quality comparison requires direct actual outputs; constructor experiments use engineering evaluation".into());
    }
    let mut ids=BTreeSet::new();let mut roots=BTreeSet::new();let mut input_types=BTreeMap::new();
    if scope.mechanisms.len()<2{return Err("E_INPUT: retained baseline and candidate mechanisms required".into());}
    let baseline=scope.mechanisms.iter().find(|m|m["id"]==scope.baseline).ok_or("E_SCOPE: absent exact baseline mechanism")?;
    for m in &scope.mechanisms{
        validate_mechanism(m)?;
        if !ids.insert(text(m,"id")?.to_owned())||m["id"]=="without"{return Err("E_TYPE: unique mechanism ids; without is reserved for the explicit absence arm".into());}
        if meaning_contract(m)!=meaning_contract(baseline){
            return Err("E_INCOMPATIBLE: compared output and meaning contracts differ; explicit representation correspondence is required".into());
        }
        for(root,t)in m["contract"]["inputTypes"].as_object().ok_or("E_TYPE: mechanism input contracts")?{
            if input_types.insert(root.clone(),t.clone()).is_some_and(|old|old!=*t){return Err("E_INCOMPATIBLE: same input identity changed interpretation between mechanisms".into());}
        }
        for root in m["sourceRoots"].as_array().ok_or("E_PROVENANCE: actual transitive mechanism lineage")?{roots.insert(root.as_str().ok_or("E_TYPE: source root")?.to_owned());}
    }
    if let Some(d)=&scope.downstream{
        validate_mechanism(&d.consumer)?;pointer(&d.input_slot)?;
        if d.input_slot.is_empty(){return Err("E_SCOPE: consumer mechanism slot cannot replace its entire root input".into());}
        let analysis=engineering::analyze_program(&d.consumer["program"],Some(&d.consumer["contract"]["inputTypes"]))?;
        if !analysis["inputPaths"].as_array().is_some_and(|paths|paths.iter().filter_map(Value::as_str).any(|p|under(p,&d.input_slot))){
            return Err("E_EVIDENCE: actual consumer has no use of the declared mechanism input slot".into());
        }
        let expected=d.consumer["contract"]["inputTypes"][&d.input_slot].as_str().ok_or("E_TYPE: downstream mechanism slot needs its typed input contract")?;
        let supplied=text(&baseline["contract"],"outputType")?;
        if expected!="any"&&expected!=supplied&&!(expected=="number"&&supplied=="integer"){
            return Err("E_INCOMPATIBLE: producer output cannot satisfy the actual consumer slot type".into());
        }
        for semantics in [&baseline["contract"]["semantics"],&d.consumer["contract"]["semantics"]]{
            if !semantics.is_null()&&!semantics.is_object(){return Err("E_INCOMPATIBLE: downstream meaning correspondence requires explicit directional contracts".into());}
        }
        let produced_meaning=&baseline["contract"]["semantics"]["output"];
        let consumed_meaning=&d.consumer["contract"]["semantics"]["inputs"][&d.input_slot];
        if produced_meaning!=consumed_meaning||!d.consumer["contract"]["semantics"]["input"].is_null(){
            return Err("E_INCOMPATIBLE: downstream input slot meaning differs from the producer output; explicit correspondence required".into());
        }
        for root in d.consumer["sourceRoots"].as_array().ok_or("E_PROVENANCE: consumer source closure")?{roots.insert(root.as_str().ok_or("E_TYPE: consumer source root")?.to_owned());}
    }
    for case in &cases{
        if case.partition=="fit"||roots.contains(&case.source_root){return Err("E_SCOPE: all compared producer and consumer source lineages must be disjoint from every comparison case".into());}
        for(path,t)in &input_types{
            if case.input.pointer(path).is_none_or(|value|!matches_type(value,t.as_str().unwrap_or(""))){
                return Err(format!("E_DOMAIN: frozen input does not satisfy mechanism input contract at {path}"));
            }
        }
        if scope.downstream.as_ref().is_some_and(|d|case.input.pointer(&d.input_slot).is_some()){
            return Err("E_SCOPE: comparison input already contains the producer's reserved consumer slot".into());
        }
        if let Some(d)=&scope.downstream{
            for(path,t)in d.consumer["contract"]["inputTypes"].as_object().ok_or("E_TYPE: actual consumer input contract")?{
                if under(path,&d.input_slot){continue;}
                if case.input.pointer(path).is_none_or(|value|!matches_type(value,t.as_str().unwrap_or(""))){
                    return Err(format!("E_DOMAIN: frozen input does not satisfy the actual consumer outside input at {path}"));
                }
            }
        }
        for c in &scope.quality_contract.criteria{
            if let Some(path)=&c.expected_pointer{
                let expected=case.output.pointer(path).ok_or("E_EVIDENCE: frozen criterion expected output is absent")?;
                if c.kind=="quantity"&&quality::quantity(expected).is_none(){return Err("E_EVIDENCE: exact typed target required".into());}
                if c.kind=="numeric"&&exact_number(expected).is_none(){
                    return Err("E_EVIDENCE: frozen numerical target must be a finite JSON number or canonical rational".into());
                }
            }
        }
    }
    let mut contrast_ids=BTreeSet::new();
    for c in &scope.contrasts{
        if c.id.is_empty()||c.hypothesis.is_empty()||c.reference==c.intervention||!contrast_ids.insert(&c.id){return Err("E_TYPE: distinct named controlled intervention required".into());}
        contrast_changes(scope,c)?;
    }
    let mut result=Vec::new();
    for m in &scope.mechanisms{
        let program=if let Some(d)=&scope.downstream{compose(Some(m),&d.consumer,&d.input_slot,None)?}else{m["program"].clone()};
        result.push(json!({"id":m["id"],"program":program,"trainingRoots":roots,
            "origin":{"mechanismRevision":m["revision"],"programDigest":m["programDigest"],
                "consumerRevision":scope.downstream.as_ref().map(|d|&d.consumer["revision"]),
                "consumerProgramDigest":scope.downstream.as_ref().map(|d|&d.consumer["programDigest"]),
                "producerEagerlyExecutedBeforeCompletedConsumer":scope.downstream.is_some(),"activationAuthority":false}}));
    }
    if let Some(d)=&scope.downstream{if let Some(absent)=&d.without_value{
        result.push(json!({"id":"without","program":compose(None,&d.consumer,&d.input_slot,Some(absent))?,"trainingRoots":roots,
            "origin":{"consumerRevision":d.consumer["revision"],"absenceValueDigest":digest("control.development.absent-value",absent)?,"activationAuthority":false}}));
    }}
    Ok(result)
}

fn seal(s:&State)->Result<Value,String>{let v=encoded(s)?;Ok(json!({"state":v,"digest":digest(DOMAIN,&v)?}))}
fn start(q:&Value)->Result<State,String>{
    let scope:Scope=serde_json::from_value(json!({"baseline":q["baseline"],"mechanisms":q["mechanisms"],"cases":q["cases"],
        "qualityContract":q["qualityContract"],"downstream":q.get("downstream"),"contrasts":q.get("contrasts").cloned().unwrap_or(json!([]))}))
        .map_err(|e|format!("E_TYPE: frozen development comparison: {e}"))?;
    let compiled=compiled(&scope)?;let scope_digest=digest(SCOPE_DOMAIN,&encoded(&scope)?)?;
    Ok(State{schema:"asterion.control.development-comparison/1".into(),scope,scope_digest,compiled,engine:None,
        measurements:Vec::new(),assessment:None,native_steps:0,measurement_work:0,revision:0})
}
fn engine_complete(s:&State)->bool{s.engine.as_ref().is_some_and(|e|e["state"]["candidateIndex"].as_u64()==Some(s.compiled.len()as u64))}
fn open(cp:&Value)->Result<State,String>{
    if cp["digest"]!=digest(DOMAIN,&cp["state"])?{return Err("E_INTEGRITY: development comparison checkpoint".into());}
    let s:State=serde_json::from_value(cp["state"].clone()).map_err(|e|format!("E_CHECKPOINT: development comparison: {e}"))?;
    if s.schema!="asterion.control.development-comparison/1"||s.scope_digest!=digest(SCOPE_DOMAIN,&encoded(&s.scope)?)?
        ||s.compiled!=compiled(&s.scope)?{return Err("E_REVISION: frozen mechanisms, quality contracts or consumer composition changed".into());}
    let cases=engineering::observations(&s.scope.cases,false)?;
    if s.measurements.len()>cases.len().saturating_mul(s.compiled.len())||!s.measurements.is_empty()&&!engine_complete(&s){
        return Err("E_CHECKPOINT: quality measurement cursor precedes actual candidate execution".into());
    }
    if let Some(e)=&s.engine{
        if e["digest"]!=digest("control.engineering.comparison-checkpoint",&e["state"])?||e["state"]["cases"]!=s.scope.cases
            ||e["state"]["candidates"]!=json!(s.compiled)||e["state"]["baseline"]!=s.scope.baseline{
            return Err("E_INTEGRITY: embedded native comparison escaped its frozen development scope".into());
        }
    }else if s.native_steps!=0||!s.measurements.is_empty(){return Err("E_CHECKPOINT: measurements without evaluator execution".into());}
    Ok(s)
}

fn dimension(c:&Criterion,actual:Option<&Value>,expected:&Value,cancel:&AtomicBool)->Value{
    let base=json!({"id":c.id,"kind":c.kind,"hard":c.hard,"actualPointer":c.actual_pointer});
    let mut row=base;
    let Some(actual)=actual.and_then(|v|v.pointer(&c.actual_pointer))else{
        row["passed"]=json!(false);row["status"]=json!("missing-or-unproduced-output");return row;
    };
    row["observedType"]=json!(kind(actual));
    match c.kind.as_str(){
        "exact"=>{
            row["passed"]=json!(Some(actual)==expected.pointer(c.expected_pointer.as_deref().unwrap_or("")));
            row["status"]=json!("measured-exact-value");
        },
        "type"=>{row["passed"]=json!(matches_type(actual,c.value_type.as_deref().unwrap_or("")));row["status"]=json!("measured-type");},
        "range"=>{
            let n=exact_number(actual);let minimum=c.minimum.as_ref().and_then(exact_number);let maximum=c.maximum.as_ref().and_then(exact_number);
            row["passed"]=json!(n.as_ref().is_some_and(|v|minimum.as_ref().is_none_or(|lo|v>=lo)&&maximum.as_ref().is_none_or(|hi|v<=hi)));
            row["status"]=json!(if n.is_some(){"measured-invariant"}else{"invalid-numeric-output"});
            row["minimum"]=json!(c.minimum);row["maximum"]=json!(c.maximum);row["exactNumericDecision"]=json!(true);
        },
        "semantic-proof"|"linguistic-fidelity"|"observed-plan"|"spatial-correspondence"|"engineering-regression"=>{
            let verified=expected.pointer(c.expected_pointer.as_deref().unwrap_or(""))
                .and_then(|e|quality::check(&c.kind,actual,e,cancel));
            row["passed"]=json!(verified==Some(true));
            row["status"]=json!(if verified.is_some(){"condition-measured"}else{"invalid-or-unreplayable-evidence"});
        },
        "numeric"|"quantity"=>{
            let frozen=expected.pointer(c.expected_pointer.as_deref().unwrap_or(""));
            let (n,target)=if c.kind=="quantity"{
                match quality::quantity(actual).zip(frozen.and_then(quality::quantity)){
                    Some(((meaning,unit,value),(required,dimension,reference))) if meaning==required&&unit==dimension=>{
                        row["referenceDimension"]=json!(dimension);(Some(value),Some(reference))
                    }
                    _=>{row["passed"]=json!(false);row["status"]=json!("incompatible-quantity");return row;}
                }
            }else{(exact_number(actual),frozen.and_then(exact_number))};
            let error=n.as_ref().zip(target.as_ref()).map(|(v,t)|(v-t).abs());
            let allowance=target.as_ref().map(|t|c.absolute_tolerance.as_ref().and_then(exact_number).unwrap_or_else(BigRational::zero)
                +c.relative_tolerance.as_ref().and_then(exact_number).unwrap_or_else(BigRational::zero)*t.abs());
            row["passed"]=json!(error.as_ref().zip(allowance.as_ref()).is_some_and(|(e,a)|e<=a));
            row["status"]=json!(if error.is_some()&&allowance.is_some(){"measured-numeric-residual"}else{"invalid-numeric-measurement"});
            row["absoluteErrorExact"]=error.as_ref().map(rational_record).unwrap_or(Value::Null);
            row["allowanceExact"]=allowance.as_ref().map(rational_record).unwrap_or(Value::Null);
            // Cross-language JSON encoders may rewrite 1.0 as 1. Keep only
            // labelled decimal strings for optional display approximations so
            // authenticated measurements survive the Java persistence path.
            row["absoluteErrorApproximateDecimal"]=json!(error.as_ref().and_then(ToPrimitive::to_f64).filter(|n|n.is_finite()).map(|n|n.to_string()));
            row["allowanceApproximateDecimal"]=json!(allowance.as_ref().and_then(ToPrimitive::to_f64).filter(|n|n.is_finite()).map(|n|n.to_string()));
            row["numericDecision"]=json!("exact JSON-decimal/rational comparison; approximate decimal strings are display-only");
        },
        _=>unreachable!("validated quality contract"),
    }row
}
fn observed<'a>(s:&'a State,candidate:usize,case:usize)->Result<&'a Value,String>{
    let r=&s.engine.as_ref().ok_or("E_INCOMPLETE: no actual native comparison")?["state"]["results"][candidate];
    if r["id"]!=s.compiled[candidate]["id"]||r["evaluation"]["programDigest"]!=digest("control.engineering.source",&s.compiled[candidate]["program"])?{
        return Err("E_INTEGRITY: actual measured implementation identity changed".into());
    }
    r["evaluation"]["results"].as_array().and_then(|rows|rows.get(case)).ok_or_else(||"E_INCOMPLETE: missing actual native case output".into())
}
fn measure_row(s:&State,case:&Observation,candidate:usize,index:usize,cancel:&AtomicBool)->Result<Value,String>{
    let actual=observed(s,candidate,index)?;
    if actual["observation"]!=case.id||actual["sourceRoot"]!=case.source_root||actual["partition"]!=case.partition{
        return Err("E_INTEGRITY: actual quality case identity differs from frozen comparison".into());
    }
    let output=actual.get("actual");
    let output_type=if let Some(d)=&s.scope.downstream{text(&d.consumer["contract"],"outputType")?}
        else{text(&s.scope.mechanisms[candidate]["contract"],"outputType")?};
    let contract_satisfied=output.is_some_and(|v|matches_type(v,output_type));
    let dimensions=s.scope.quality_contract.criteria.iter().map(|c|dimension(c,output,&case.output,cancel)).collect::<Vec<_>>();
    let hard=contract_satisfied&&dimensions.iter().filter(|d|d["hard"]==true).all(|d|d["passed"]==true);
    Ok(json!({"implementation":s.compiled[candidate]["id"],"observation":case.id,"sourceRoot":case.source_root,"partition":case.partition,
        "inputDigest":digest("control.development.case-input",&case.input)?,"expectedDigest":digest("control.development.case-expected",&case.output)?,
        "outputDigest":output.map(|v|digest("control.development.actual-output",v)).transpose()?,
        "actual":output,"executionCompleted":output.is_some(),"executionError":actual.get("error"),
        "outputContractSatisfied":contract_satisfied,"requiredOutputType":output_type,
        "dimensions":dimensions,"hardRequirementsPassed":hard,"nativeReceipt":actual["receipt"],
        "qualityContractDigest":digest("control.development.quality-contract",&encoded(&s.scope.quality_contract)?)?}))
}
fn pairing(scope:&Scope,before:&[&Value],after:&[&Value])->Result<Value,String>{
    if before.len()!=after.len(){return Err("E_INTEGRITY: quality comparison denominator changed".into());}
    let mut wins=Vec::new();let mut regressions=Vec::new();let mut failures=Vec::new();let mut retention=true;let mut execution=true;
    for (a,z)in before.iter().zip(after){
        if a["observation"]!=z["observation"]||a["inputDigest"]!=z["inputDigest"]||a["expectedDigest"]!=z["expectedDigest"]{
            return Err("E_INTEGRITY: quality comparison cases are not matched".into());
        }
        execution&=z["executionCompleted"]==true;
        for (i,c)in scope.quality_contract.criteria.iter().enumerate(){
            let x=&a["dimensions"][i];let y=&z["dimensions"][i];
            let passed=y["passed"]==true;
            let numeric=recorded_ratio(&x["absoluteErrorExact"]).zip(recorded_ratio(&y["absoluteErrorExact"]));
            let improved=x["passed"]!=true&&passed||numeric.as_ref().is_some_and(|(old,new)|new<old&&
                c.minimum_gain.as_ref().and_then(exact_number).is_none_or(|floor|old-new>=floor));
            let regressed=x["passed"]==true&&!passed||numeric.as_ref().is_some_and(|(old,new)|new>old);
            let row=json!({"observation":z["observation"],"partition":z["partition"],"dimension":c.id,"hard":c.hard,
                "before":x,"after":y});
            if improved{wins.push(row.clone());}if regressed{regressions.push(row.clone());}
            if c.hard&&!passed{failures.push(row);}
            if z["partition"]=="retention"&&(regressed||c.hard&&!passed){retention=false;}
        }
        if z["executionCompleted"]!=true{failures.push(json!({"observation":z["observation"],"dimension":"execution","hard":true,"error":z["executionError"]}));}
        if z["outputContractSatisfied"]!=true{
            failures.push(json!({"observation":z["observation"],"dimension":"mechanism-output-contract","hard":true,"requiredType":z["requiredOutputType"]}));
            if z["partition"]=="retention"{retention=false;}
        }
    }
    let eligible=execution&&failures.is_empty()&&retention&&regressions.is_empty()&&!wins.is_empty();
    Ok(json!({"observedImprovements":wins,"observedRegressions":regressions,"hardFailures":failures,
        "allHardRequirementsPassed":failures.is_empty()&&execution,"retentionPassed":retention,
        "executionComplete":execution,"casesRequired":after.len(),"casesObserved":after.len(),
        "supportedForReview":eligible,"weightedAggregateScore":false,
        "decision":if !execution{"execution-failure"}else if !failures.is_empty(){"hard-requirement-failure"}
            else if !regressions.is_empty(){"regression"}else if eligible{"scoped-benefit-observed"}else{"inconclusive"}}))
}
fn assessment(s:&State,cases:&[Observation])->Result<Value,String>{
    let rows=|id:&str|s.measurements.iter().filter(|m|m["implementation"]==id).collect::<Vec<_>>();
    let before=rows(&s.scope.baseline);let mut alternatives=Vec::new();
    for compiled in &s.compiled{
        let id=text(compiled,"id")?;let compared=pairing(&s.scope,&before,&rows(id))?;
        alternatives.push(json!({"id":id,"executionProgramDigest":digest("control.engineering.source",&compiled["program"])?,
            "origin":compiled["origin"],"comparison":compared,"candidateReviewRecommended":id!=s.scope.baseline&&compared["supportedForReview"]==true}));
    }
    let mut hypotheses=Vec::new();
    for c in &s.scope.contrasts{
        let compared=pairing(&s.scope,&rows(&c.reference),&rows(&c.intervention))?;
        let changes=contrast_changes(&s.scope,c)?;
        hypotheses.push(json!({"id":c.id,"hypothesis":c.hypothesis,"reference":c.reference,"intervention":c.intervention,
            "actualChangedPaths":changes,"frozenControls":c.changed_paths,"controlledComparison":compared,
            "status":if compared["supportedForReview"]==true{"supported-scoped-intervention"}else if compared["executionComplete"]!=true{"incomplete-observation"}else{"cause-unresolved"},
            "causeEstablished":false,"unobservedInfluencesExcluded":false,
            "nextExperiment":if compared["supportedForReview"]==true{"fresh-source independent confirmation and separate authorized review"}
                else if compared["executionComplete"]!=true{"repair or resource-admit the failed exact execution before attribution"}
                else if compared["observedRegressions"].as_array().is_some_and(|r|!r.is_empty()){"retain the predecessor; isolate the regression on new matched evidence"}
                else{"freeze a discriminating alternative intervention and fresh evidence"}}));
    }
    let deficiencies=before.iter().filter(|row|row["hardRequirementsPassed"]!=true)
        .map(|row|json!({"case":row["observation"],"sourceRoot":row["sourceRoot"],"actual":row["actual"],
            "outputDigest":row["outputDigest"],"failedDimensions":row["dimensions"].as_array().unwrap().iter().filter(|d|d["passed"]!=true).collect::<Vec<_>>(),
            "causeEstablished":false,"partition":row["partition"]})).collect::<Vec<_>>();
    Ok(json!({"schema":"asterion.control.development-assessment/1","scopeDigest":s.scope_digest,"baseline":s.scope.baseline,
        "capability":s.scope.quality_contract.capability,"qualityContract":s.scope.quality_contract,
        "casesRequired":cases.len(),"implementationsRequired":s.compiled.len(),"alternatives":alternatives,
        "deficiencies":deficiencies,"hypotheses":hypotheses,
        "dependencyEvidence":s.scope.mechanisms.iter().map(|m|json!({"id":m["id"],"revision":m["revision"],"declared":m["dependencies"],
            "reachedInternalDependencies":"unmeasured","necessaryDependencies":"unmeasured","causalContribution":"unmeasured"})).collect::<Vec<_>>(),
        "downstream":s.scope.downstream.as_ref().map(|d|json!({"consumer":d.consumer["id"],"revision":d.consumer["revision"],
            "programDigest":d.consumer["programDigest"],"inputSlot":d.input_slot,"outsideInputs":"same immutable whole-root case input",
            "candidateExecution":"one eager real producer call before completed consumer output","withoutArm":d.without_value.is_some(),
            "observedUseIsNotCausalNecessity":true})),
        "evidenceStatus":"source-disjoint developmental comparison; source authenticity and independence require trusted host review",
        "exposedEvidenceReusableAsFreshQualification":false,"causesEstablished":false,"independentQualification":false,
        "activationAuthorized":false,"publicationAuthorized":false,"physicalDeviceQualification":false,
        "limitations":["typed exact, scalar numeric, range and type criteria do not measure unrestricted semantic or artistic quality",
            "native transition work is not wall-clock, energy or phone capacity","declared controls do not establish completeness of all causal influences"]}))
}

pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    for prohibited in ["scores","results","assessment","observations","diagnosis"]{
        if q.get(prohibited).is_some(){return Err("E_AUTHORITY: diagnosis only consumes its own authenticated actual execution checkpoint".into());}
    }
    let grant=q.get("grant").cloned().unwrap_or(json!({}));
    let steps=grant["steps"].as_u64().unwrap_or(4096);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    if steps==0||memory==0{return Err("E_RESOURCE: positive renewable development grant required".into());}
    if resident(q)?.saturating_mul(2)>memory{return Err("E_RESOURCE: development input and continuation exceed the admitted working memory".into());}
    let mut s=if let Some(cp)=q.get("checkpoint"){
        for frozen in ["baseline","mechanisms","cases","qualityContract","downstream","contrasts"]{
            if q.get(frozen).is_some(){return Err("E_REVISION: resume cannot replace frozen development inputs".into());}
        }open(cp)?
    }else{
        if q["operation"].as_str().is_some_and(|op|op.ends_with("resume")||op.ends_with("diagnose")){
            return Err("E_AUTHORITY: comparison continuation required".into());
        }start(q)?
    };
    if q["operation"]=="cognition.development.diagnose"&&s.assessment.is_none(){
        return Err("E_INCOMPLETE: finish the frozen comparison before diagnosing its actual observations".into());
    }
    let before=s.native_steps;let before_measure=s.measurement_work;let mut used=0u64;let mut blocker=Value::Null;
    if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});}
    else if !engine_complete(&s){
        let reserved=resident(&encoded(&s)?)?.saturating_mul(2);
        if reserved>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":reserved.saturating_add(1)});}
        else{
            let mut local=grant.clone();local["memoryBytes"]=json!(memory-reserved);local["steps"]=json!(steps);
            let request=if let Some(cp)=&s.engine{json!({"operation":"cognition.engineering.compare.resume","checkpoint":cp,"grant":local})}
                else{json!({"operation":"cognition.engineering.compare","baseline":s.scope.baseline,"candidates":s.compiled,"cases":s.scope.cases,"grant":local})};
            let observed=engineering::execute_cancelable(&request,cancel)?;
            used=observed["receipt"]["nativeStepsThisGrant"].as_u64().ok_or("E_INVARIANT: native comparison work receipt")?;
            s.native_steps=s.native_steps.checked_add(used).ok_or("E_RESOURCE: native work counter")?;
            s.engine=Some(observed["checkpoint"].clone());blocker=observed["blocker"].clone();
            for field in ["minimumMemoryBytes","requestedMemoryBytes"]{if let Some(n)=blocker[field].as_u64(){blocker[field]=json!(n.saturating_add(reserved));}}
        }
    }
    let cases=engineering::observations(&s.scope.cases,false)?;
    if engine_complete(&s)&&s.assessment.is_none()&&!cancel.load(Ordering::Acquire){
        let required=cases.len().checked_mul(s.compiled.len()).ok_or("E_RESOURCE: comparison denominator")?;
        while s.measurements.len()<required{
            if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
            let cursor=s.measurements.len();let candidate=cursor/cases.len();let index=cursor%cases.len();let actual=observed(&s,candidate,index)?;
            let work=resident(actual)?.saturating_add(resident(&cases[index].output)?).div_ceil(64)
                .saturating_add(s.scope.quality_contract.criteria.len()as u64).saturating_add(1);
            if work>steps.saturating_sub(used){blocker=work_blocker("measurement-work",work,steps);break;}
            let row=measure_row(&s,&cases[index],candidate,index,cancel)?;
            if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
            let wanted=resident(&encoded(&s)?)?.saturating_mul(2).saturating_add(resident(&row)?.saturating_mul(3));
            if wanted>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":wanted,"resourceClass":"memory","requestedMemoryBytes":wanted});break;}
            s.measurements.push(row);used+=work;s.measurement_work=s.measurement_work.checked_add(work).ok_or("E_RESOURCE: measurement work counter")?;
        }
        if s.measurements.len()==required&&!cancel.load(Ordering::Acquire){
            let work=resident(&json!(s.measurements))?.div_ceil(32).saturating_add((required as u64).saturating_mul(s.scope.contrasts.len()as u64+1));
            if work>steps.saturating_sub(used){blocker=work_blocker("diagnostic-work",work,steps);}
            else{
                let report=assessment(&s,&cases)?;let wanted=resident(&encoded(&s)?)?.saturating_mul(2).saturating_add(resident(&report)?.saturating_mul(3));
                if wanted>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":wanted,"resourceClass":"memory","requestedMemoryBytes":wanted});}
                else{s.assessment=Some(report);s.measurement_work=s.measurement_work.checked_add(work).ok_or("E_RESOURCE: diagnostic work counter")?;blocker=Value::Null;}
            }
        }
    }
    s.revision=s.revision.checked_add(1).ok_or("E_RESOURCE: development continuation revision")?;
    let complete=s.assessment.is_some();
    Ok(json!({"schema":"asterion.control.development-comparison-result/1","state":if complete{"compared"}else{"suspended"},
        "complete":complete,"objectiveComplete":false,"scopeDigest":s.scope_digest,"assessment":s.assessment,
        "measurements":s.measurements,"checkpoint":seal(&s)?,"blocker":blocker,
        "progress":{"zeroProgress":s.native_steps==before&&s.measurement_work==before_measure,
            "nativeStepsCompleted":s.native_steps,"measurementRowsCompleted":s.measurements.len()},
        "receipt":{"nativeStepsThisGrant":s.native_steps-before,"nativeStepsTotal":s.native_steps,
            "measurementWorkThisGrant":s.measurement_work-before_measure,"measurementWorkTotal":s.measurement_work,
            "measurementRowsCompleted":s.measurements.len(),"measurementRowsRequired":cases.len()*s.compiled.len(),
            "revision":s.revision,"hostAuthenticatedContinuationRequired":true},
        "independentQualification":false,"activationAuthorized":false,"publicationAuthorized":false}))
}

/// A concrete reversible proposal for the existing host review transaction.
/// Even a completely successful developmental comparison cannot issue the
/// independent qualification or authority needed to activate this candidate.
pub(super) fn prepare_review(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: mechanism review preparation".into());}
    let s=open(q.get("checkpoint").ok_or("E_AUTHORITY: authenticated completed comparison required")?)?;
    let assessment=s.assessment.as_ref().ok_or("E_INCOMPLETE: actual output measurements and diagnosis required")?;
    let id=text(q,"candidateId")?;
    let candidate=s.scope.mechanisms.iter().find(|m|m["id"]==id).ok_or("E_SCOPE: reviewed candidate absent from frozen comparison")?;
    let baseline=s.scope.mechanisms.iter().find(|m|m["id"]==s.scope.baseline).ok_or("E_CHECKPOINT: retained baseline absent")?;
    if candidate==baseline||q.get("currentBaseline")!=Some(baseline){
        return Err("E_STALE: review must bind the exact current retained baseline and a distinct candidate".into());
    }
    let decision=assessment["alternatives"].as_array().and_then(|rows|rows.iter().find(|row|row["id"]==id))
        .ok_or("E_INCOMPLETE: completed candidate quality comparison missing")?;
    if decision["candidateReviewRecommended"]!=true||decision["comparison"]["allHardRequirementsPassed"]!=true
        ||decision["comparison"]["retentionPassed"]!=true||decision["comparison"]["observedRegressions"].as_array().is_none_or(|r|!r.is_empty()){
        return Err("E_QUALITY: actual hard failure, regression, incomplete observation or absent benefit prevents review preparation".into());
    }
    if candidate["contract"]!=baseline["contract"]{
        return Err("E_INCOMPATIBLE: activation preparation needs exact contract compatibility or a separately implemented correspondence migration".into());
    }
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let estimate=resident(candidate)?.saturating_add(resident(baseline)?).saturating_add(resident(assessment)?);
    if estimate.saturating_mul(2)>memory{return Err("E_RESOURCE: review proposal exceeds admitted working memory".into());}
    let bytes=serde_json::to_vec(candidate).map_err(|e|e.to_string())?.len();
    let proposal=json!({"schema":"asterion.control.mechanism-review-proposal/1","candidate":candidate,"baseline":baseline,
        "capability":s.scope.quality_contract.capability,"comparisonScopeDigest":s.scope_digest,
        "assessmentDigest":digest("control.development.actual-assessment",assessment)?,
        "qualityContractDigest":digest("control.development.quality-contract",&encoded(&s.scope.quality_contract)?)?,
        "sourceClosure":candidate["sourceRoots"],"dependencies":candidate["dependencies"],
        "rollback":{"retainedPredecessor":baseline,"atomicHostTransactionRequired":true},
        "resourceEstimate":{"candidateSerializedBytes":bytes,"reviewLiveJsonBytes":estimate,"basis":"source-derived; not measured target capacity"},
        "independentQualificationRequired":true,"freshIndependentEvidenceRequired":true,
        "compatibility":"exact input, output and meaning contracts","activationAuthorized":false,"publicationAuthorized":false,
        "requires":"trusted host evidence/source authentication, separate independent qualification, explicit scoped activation authority, durable atomic predecessor retention"});
    Ok(json!({"proposalDigest":digest("control.development.mechanism-review-proposal",&proposal)?,"proposal":proposal,
        "independentQualification":false,"activationAuthorized":false}))
}
