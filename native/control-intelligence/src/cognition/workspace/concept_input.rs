//! Exact typed composition of already acquired pure native concepts. The
//! owner can select a current model lexeme and supply arbitrary JSON data;
//! learned speech acts reach the same typed application lane. A prior value
//! is a sealed contextual observation, never a program or effect permission.
use super::*;
const SCHEMA:&str="asterion.control.prior-grounded-value/1";
const FIELD:&str="lastGroundedValue";

pub(super) fn explicit(s:&mut Interaction,grant:&Value)->Result<bool,String>{
    let original=s.text.trim();
    let Some(prefix)=["apply concept ","run concept "].into_iter().find(|p|original.get(..p.len()).is_some_and(|head|head.eq_ignore_ascii_case(p)))else{return Ok(false);};
    let Some((label,data))=original[prefix.len()..].split_once(" with ")else{
        reject(s,"typed-concept-input",json!({"detail":"Name one acquired concept and supply its JSON input after 'with'."}));return Ok(true);
    };
    let required=crate::cognition::engineering::resident_bytes(&encode(s)?)?.saturating_mul(8)
        .saturating_add((data.len() as u64).saturating_mul(32));
    if required>grant["memoryBytes"].as_u64().unwrap_or(64<<20){s.blocker=json!({"kind":"memory","minimumMemoryBytes":required});return Ok(true);}
    let label=label.trim();let Ok(input)=serde_json::from_str::<Value>(data.trim())else{
        reject(s,"typed-concept-input",json!({"detail":"Supply complete JSON data; no program was run."}));return Ok(true);
    };
    let mut identities=BTreeSet::new();
    if s.model["lexicalMeanings"].get(label).is_some(){identities.insert(label.to_owned());}
    else{for lexeme in s.model["grammar"]["lexemes"].as_array().into_iter().flatten(){
        if lexeme["lemma"]==label||lexeme["forms"].as_array().into_iter().flatten().any(|form|form["text"]==label){
            if let Some(id)=lexeme["id"].as_str(){identities.insert(id.to_owned());}
        }
    }}
    let mut candidates=vec![];
    for id in identities{for row in s.model["lexicalMeanings"][&id].as_array().into_iter().flatten(){
        let concept=&row["value"];
        if concept["kind"]=="executable-concept"&&concept["programDigest"].is_string()&&concept["evidenceDigest"].is_string(){
            candidates.push(json!({"lexeme":id,"concept":{"kind":"executable-concept","programDigest":concept["programDigest"],"evidenceDigest":concept["evidenceDigest"]}}));
        }
    }}
    if candidates.len()!=1{
        reject(s,"exact-operational-concept",json!({"detail":"Select one exact available acquired concept; absent or ambiguous concepts are not executed.","matchingConcepts":candidates.iter().map(|row|&row["lexeme"]).collect::<Vec<_>>(),"externalEffectsAuthorized":false}));return Ok(true);
    }
    let choice=&candidates[0];
    s.meaning=json!({"act":"apply-concept","lexeme":choice["lexeme"],"concept":choice["concept"],"input":input,"composition":"explicit-typed-concept/1"});
    s.interpretations=json!([{"meaning":s.meaning,"interpretationAuthority":"exact current acquired operational identity and owner-supplied JSON"}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;
    Ok(true)
}
fn reference(value:&Value)->Result<Option<&str>,String>{
    if value["kind"]!="prior-grounded-result"{return Ok(None);}
    if value.as_object().is_none_or(|fields|fields.len()!=2)||!value["path"].is_string(){return Err("E_EVIDENCE: exact prior grounded value reference requires a JSON pointer".into());}
    let path=value["path"].as_str().unwrap();if !path.is_empty()&&!path.starts_with('/') {return Err("E_EVIDENCE: invalid prior grounded result pointer".into());}
    let mut chars=path.chars();while let Some(c)=chars.next(){if c=='~'&&!matches!(chars.next(),Some('0'|'1')){return Err("E_EVIDENCE: invalid prior grounded result pointer escape".into());}}
    Ok(Some(path))
}
fn prior(s:&Interaction)->Result<(&Value,&Value),String>{
    let record=&s.discourse[FIELD];let body=&record["body"];let value=&s.discourse["lastValue"];
    if body["schema"]!=SCHEMA||body["modelRevision"]!=s.model["revision"]||body["source"]!=s.discourse["lastValueSource"]||
        body["source"].as_str().is_none_or(str::is_empty)||s.discourse.get("lastValue").is_none()||
        body["valueDigest"]!=digest("control.prior-grounded-value",value)?||body["sourceDependencies"]!=s.discourse["lastValueSources"]||
        body["sourceDependencies"].as_array().is_none_or(|roots|roots.is_empty()||roots.iter().any(|v|v.as_str().is_none_or(str::is_empty)))||
        body["externalEffectsAuthorized"]!=false||record["digest"]!=digest("control.sealed-prior-grounded-value",body)?{
        return Err("E_EVIDENCE: no current exact native grounded result in this model and conversation".into());
    }Ok((record,value))
}
fn resolve(value:&Value,prior:&Value,cancel:&AtomicBool)->Result<Value,String>{
    if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: grounded input composition".into());}
    if let Some(path)=reference(value)?{return prior.pointer(path).cloned().ok_or_else(||"E_EVIDENCE: prior grounded result path unavailable".into());}
    Ok(match value{Value::Array(items)=>Value::Array(items.iter().map(|v|resolve(v,prior,cancel)).collect::<Result<_,_>>()?),
        Value::Object(fields)=>Value::Object(fields.iter().map(|(key,value)|Ok((key.clone(),resolve(value,prior,cancel)?))).collect::<Result<_,String>>()?),_=>value.clone()})
}
/// Typed reference substitution is prepared once, before the pure native
/// concept runs. The selected prior observation remains an input dependency.
pub(super) fn prepare(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
    if let Some(meaning)=s.meaning.as_object_mut(){meaning.remove("priorGroundedInput");}
    let Some(input)=s.meaning.get("input")else{return Ok(true);};
    let mut pending=vec![input];let mut paths=BTreeSet::new();let mut projections=BTreeMap::<String,u64>::new();
    while let Some(value)=pending.pop(){
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: grounded input composition".into());}
        if let Some(path)=reference(value)?{paths.insert(path.to_owned());let count=projections.entry(path.to_owned()).or_default();*count=count.checked_add(1).ok_or("E_RESOURCE: grounded input projection count")?;continue;}
        match value{Value::Array(items)=>pending.extend(items),Value::Object(fields)=>pending.extend(fields.values()),_=>{}}
    }
    if paths.is_empty(){return Ok(true);}
    let (record,previous)=prior(s)?;let mut required=crate::cognition::engineering::resident_bytes(&encode(s)?)?.saturating_mul(8);
    for(path,count)in &projections{let value=previous.pointer(path).ok_or("E_EVIDENCE: previous grounded result projection unavailable")?;
        required=required.saturating_add(crate::cognition::engineering::resident_bytes(value)?.saturating_mul(*count).saturating_mul(8));}
    if required>grant["memoryBytes"].as_u64().unwrap_or(64<<20){s.blocker=json!({"kind":"memory","minimumMemoryBytes":required});return Ok(false);}
    let resolved=resolve(input,previous,cancel)?;
    let receipt=json!({"originalResultSource":record["body"]["source"],"sourceDependencies":record["body"]["sourceDependencies"],
        "valueDigest":record["body"]["valueDigest"],"priorReceiptDigest":record["digest"],"paths":paths,"externalEffectsAuthorized":false});
    s.meaning["input"]=resolved;s.meaning["priorGroundedInput"]=receipt;Ok(true)
}
pub(super) fn input_roots(s:&Interaction)->Result<Vec<Value>,String>{
    // Only the apply-concept lane reached through prepare() may use this
    // field. Verify the unchanged prior observation again before delivery.
    if s.meaning["act"]!="apply-concept"||s.meaning.get("priorGroundedInput").is_none(){return Ok(vec![]);}
    let (record,_)=prior(s)?;let receipt=&s.meaning["priorGroundedInput"];
    if receipt["priorReceiptDigest"]!=record["digest"]||receipt["originalResultSource"]!=record["body"]["source"]||
        receipt["valueDigest"]!=record["body"]["valueDigest"]||receipt["sourceDependencies"]!=record["body"]["sourceDependencies"]||receipt["externalEffectsAuthorized"]!=false{
        return Err("E_EVIDENCE: prior grounded input provenance changed before delivery".into());
    }
    Ok(receipt["sourceDependencies"].as_array().ok_or("E_EVIDENCE: exact prior grounded roots")?.clone())
}
pub(super) fn remember(s:&mut Interaction,value:&Value,dependencies:&[Value])->Result<(),String>{
    let body=json!({"schema":SCHEMA,"modelRevision":s.model["revision"],"source":s.source,"valueDigest":digest("control.prior-grounded-value",value)?,
        "sourceDependencies":dependencies,"externalEffectsAuthorized":false});
    s.discourse[FIELD]=json!({"body":body,"digest":digest("control.sealed-prior-grounded-value",&body)?});Ok(())
}
