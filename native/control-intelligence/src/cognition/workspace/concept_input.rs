//! Exact typed composition of already acquired pure native concepts. The
//! owner can select a current model lexeme and supply arbitrary JSON data;
//! learned speech acts reach the same typed application lane. A prior value
//! is a sealed contextual observation, never a program or effect permission.
use super::*;
const SCHEMA:&str="asterion.control.prior-grounded-value/1";
const FIELD:&str="lastGroundedValue";


/// A deliberately data-only convenience syntax. A quoted JSON string, typed
/// scalar, or unquoted text can be supplied; connectors inside quotes are
/// literal. Unquoted whole-text and split interpretations are checked for ambiguity.
fn owner_values(text:&str)->Result<Vec<Value>,String>{
    let mut fields=Vec::new();let mut quote=false;let mut escape=false;let mut start=0usize;let mut cursor=0usize;
    while cursor<text.len(){
        let c=text[cursor..].chars().next().unwrap();
        if quote{if escape{escape=false;}else if c=='\\'{escape=true;}else if c=='"'{quote=false;}}
        else if c=='"'{quote=true;}else if c==','||text[cursor..].get(..5).is_some_and(|s|s.eq_ignore_ascii_case(" and ")){
            let field=text[start..cursor].trim();if field.is_empty(){return Err("E_INPUT: empty owner argument".into());}fields.push(field);
            cursor+=if c==','{1}else{5};start=cursor;continue;
        }
        cursor+=c.len_utf8();
    }
    if quote||escape{return Err("E_INPUT: incomplete quoted owner argument".into());}
    let end=text[start..].trim();if end.is_empty(){return Err("E_INPUT: empty owner argument".into());}fields.push(end);
    fields.into_iter().map(|field|{
        if let Ok(value)=serde_json::from_str::<Value>(field){if !value.is_array()&&!value.is_object(){return Ok(value);}}
        if field.starts_with('"')||field.ends_with('"'){return Err("E_INPUT: invalid quoted owner argument".into());}
        Ok(Value::String(field.to_owned()))
    }).collect()
}
fn exact_projection<'a>(model:&'a Value,lexeme:&Value,concept:&Value)->Option<&'a Value>{
    let mut rows=model["lexicalMeanings"].as_object()?.iter().filter(|(id,_)|lexeme.as_str().is_none_or(|pin|pin==id.as_str())).flat_map(|(_,rows)|rows.as_array().into_iter().flatten()).filter(|row|row["value"]["kind"]=="executable-concept"&&row["value"]["programDigest"]==concept["programDigest"]&&row["value"]["evidenceDigest"]==concept["evidenceDigest"]);
    let first=rows.next()?;if rows.next().is_some(){return None;}first["value"].get("inputProjection")
}

pub(super) fn explicit(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
    let original=s.text.trim();
    if ["list concepts","show native concepts","list acquired concepts"].into_iter().any(|name|original.eq_ignore_ascii_case(name)){
        s.meaning=json!({"act":"concept-catalog"});s.phase="concept-catalog".into();s.pending=None;s.blocker=Value::Null;return Ok(true);
    }
    let Some(prefix)=["apply concept ","run concept "].into_iter().find(|p|original.get(..p.len()).is_some_and(|head|head.eq_ignore_ascii_case(p)))else{return Ok(false);};
    let Some((label,data))=original[prefix.len()..].split_once(" with ")else{
        reject(s,"typed-concept-input",json!({"detail":"Name one acquired concept and provide its values after 'with'."}));return Ok(true);
    };
    let required=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(8)
        .saturating_add((data.len() as u64).saturating_mul(32));
    if required>grant["memoryBytes"].as_u64().unwrap_or(64<<20){s.blocker=json!({"kind":"memory","minimumMemoryBytes":required});return Ok(true);}
    let label=label.trim();let data=data.trim();let direct=serde_json::from_str::<Value>(data).ok();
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
    let projection=exact_projection(&s.model,&choice["lexeme"],&choice["concept"]);
    let input=if let Some(value)=direct.as_ref().filter(|value|value.is_object()||value.is_array()||projection.is_none()){value.clone()}
    else if let Some(projection)=projection{
        use crate::cognition::engineering::source_projection::{bind_value_pool,matches,ValueBinding};
        let direct_matches=if let Some(value)=direct.as_ref(){matches(projection,value)?}else{false};
        if direct_matches{direct.unwrap()}
        else{
            let unquoted=direct.is_none()&&!data.contains('"');
            let values=if let Some(value)=direct{vec![value]}else{match owner_values(data){Ok(values)=>values,Err(message)=>{reject(s,"typed-concept-input",json!({"detail":message}));return Ok(true);}}};
            let available=grant["memoryBytes"].as_u64().unwrap_or(64<<20).saturating_sub(required);
            let mut result=bind_value_pool(projection,&values,available,cancel)?;
            if unquoted&&values.len()>1{
                let whole=bind_value_pool(projection,&[Value::String(data.to_owned())],available,cancel)?;
                result=match(result,whole){
                    (ValueBinding::Memory(bytes),_)|(_,ValueBinding::Memory(bytes))=>ValueBinding::Memory(bytes),
                    (ValueBinding::Ambiguous,_)|(_,ValueBinding::Ambiguous)=>ValueBinding::Ambiguous,
                    (ValueBinding::Unique(a),ValueBinding::Unique(b)) if a!=b=>ValueBinding::Ambiguous,
                    (ValueBinding::Incompatible,b)=>b,(a,_)=>a,
                };
            }
            match result{
                ValueBinding::Unique(input)=>input,
                ValueBinding::Memory(bytes)=>{s.blocker=json!({"kind":"memory","minimumMemoryBytes":required.saturating_add(bytes)});return Ok(true);},
                ValueBinding::Ambiguous=>{reject(s,"typed-concept-input-ambiguous",json!({"detail":"These values fit more than one argument assignment. Specify which value belongs to which named field.","sourceInputShape":projection["shape"],"externalEffectsAuthorized":false}));return Ok(true);},
                ValueBinding::Incompatible=>{reject(s,"typed-concept-input",json!({"detail":"The supplied values do not match every original argument. Provide the missing or corrected values.","sourceInputShape":projection["shape"],"externalEffectsAuthorized":false}));return Ok(true);}
            }
        }
    }else{reject(s,"typed-concept-input",json!({"detail":"This concept has no exact source argument projection. Supply its explicit structured input."}));return Ok(true);};
    let literal_pin=digest("control.owner-concept-literal",&json!({"source":s.source,"text":s.text,"input":input}))?;
    s.meaning=json!({"act":"apply-concept","lexeme":choice["lexeme"],"concept":choice["concept"],"input":input,"composition":"explicit-typed-concept/1","ownerLiteralInputDigest":literal_pin});
    s.interpretations=json!([{"meaning":s.meaning,"interpretationAuthority":"exact acquired operational identity and owner-supplied typed data"}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;
    Ok(true)
}
/// A usable inventory of actual executable concept entries in the current
/// model only. Source programs, private corpus text and external tools are
/// not exposed or inspected. Model availability is not general qualification.
pub(super) fn catalog(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let base=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(8);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let mut entries=vec![];let mut labels=BTreeMap::new();let mut size=base;
    for lexeme in s.model["grammar"]["lexemes"].as_array().into_iter().flatten(){
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native concept catalog".into());}
        let Some(id)=lexeme["id"].as_str()else{continue;};
        if !s.model["lexicalMeanings"][id].as_array().into_iter().flatten().any(|row|row["value"]["kind"]=="executable-concept"){continue;}
        let readable=|label:&str|!label.is_empty()&&!label.chars().any(char::is_control);
        let names=lexeme["forms"].as_array().into_iter().flatten().filter_map(|row|row["text"].as_str()).filter(|label|readable(label)).collect::<BTreeSet<_>>();
        let label=lexeme["lemma"].as_str().filter(|label|readable(label)).or_else(||names.iter().next().copied()).unwrap_or(id);
        labels.insert(id,label);
    }
    let mut label_counts=BTreeMap::new();for label in labels.values(){*label_counts.entry(*label).or_insert(0usize)+=1;}
    let mut lines=vec![];
    if let Some(lexical)=s.model["lexicalMeanings"].as_object(){for (id,rows) in lexical{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native concept catalog".into());}
        let concepts=rows.as_array().into_iter().flatten().filter(|row|row["value"]["kind"]=="executable-concept").collect::<Vec<_>>();
        if concepts.is_empty(){continue;}
        let label=labels.get(id.as_str()).copied().unwrap_or(id);
        let term=if concepts.len()==1{let value=&concepts[0]["value"];
            let fields=value["inputProjection"]["shape"]["fields"].as_object().map(|fields|fields.keys().cloned().collect::<Vec<_>>());
            json!({"lexeme":id,"label":label,"inputFields":fields,"exactSelectableMeaning":true,"qualification":"grounded-within-observations"})
        }else{json!({"lexeme":id,"label":label,"exactSelectableMeaning":false,"alternatives":concepts.len()})};
        size=size.saturating_add(crate::cognition::engineering::resident_bytes(&term)?.saturating_mul(8));
        if size>memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":size});return Ok(());}
        let fields=term["inputFields"].as_array().map(|fields|fields.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "));
        let label=if label==id||label_counts.get(label).copied().unwrap_or(1)==1{label.to_owned()}else{format!("{label} ({id})")};
        lines.push(if term["exactSelectableMeaning"]==true{format!("{label} · {}",fields.filter(|names|!names.is_empty()).unwrap_or_else(||"JSON input".into()))}
            else{format!("{label} · ambiguous operational meaning; not executable without selection")});
        entries.push(term);
    }}
    let text=if lines.is_empty(){"No acquired native executable concepts in this model.".to_owned()}else{
        format!("Available acquired native concepts:\n{}\nUse: apply concept <name or ID> with values (or explicit JSON). These are source-grounded procedures, not unrestricted capabilities.",lines.join("\n"))
    };
    s.meaning=json!({"act":"concept-catalog","modelRevision":s.model["revision"]});
    s.answers=json!({"status":"catalog","resource":"acquired-native-concepts","modelRevision":s.model["revision"],"concepts":entries,"generalQualification":false,"externalEffectsAuthorized":false});
    s.responses.push(json!({"state":"computed","text":text}));s.pending=None;s.blocker=Value::Null;s.phase="done".into();Ok(())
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
fn literal(value:&Value)->Result<Option<&Value>,String>{
    if value["kind"]!="literal-json"{return Ok(None);}
    if value.as_object().is_none_or(|fields|fields.len()!=2)||value.get("value").is_none(){return Err("E_EVIDENCE: exact literal JSON data envelope".into());}
    Ok(value.get("value"))
}
fn resolve(value:&Value,prior:Option<&Value>,cancel:&AtomicBool)->Result<Value,String>{
    if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: grounded input composition".into());}
    if let Some(data)=literal(value)?{return Ok(data.clone());}
    if let Some(path)=reference(value)?{return prior.and_then(|previous|previous.pointer(path)).cloned().ok_or_else(||"E_EVIDENCE: prior grounded result path unavailable".into());}
    Ok(match value{Value::Array(items)=>Value::Array(items.iter().map(|v|resolve(v,prior,cancel)).collect::<Result<_,_>>()?),
        Value::Object(fields)=>Value::Object(fields.iter().map(|(key,value)|Ok((key.clone(),resolve(value,prior,cancel)?))).collect::<Result<_,String>>()?),_=>value.clone()})
}
/// Typed reference substitution is prepared once, before the pure native
/// concept runs. The selected prior observation remains an input dependency.
pub(super) fn prepare(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
    if let Some(meaning)=s.meaning.as_object_mut(){meaning.remove("priorGroundedInput");meaning.remove("boundConceptInputDigest");}
    let Some(input)=s.meaning.get("input")else{return Ok(true);};
    // Explicit owner JSON is data, even when it contains a record named
    // 'var' or text resembling a semantic reference. Acquired utterance
    // meanings still have to bind every semantic operand before execution.
    let owner_literal=s.meaning["composition"]=="explicit-typed-concept/1"&&
        s.meaning["ownerLiteralInputDigest"]==digest("control.owner-concept-literal",&json!({"source":s.source,"text":s.text,"input":input}))?;
    // A native acquired semantic value-pool act explicitly requests source
    // argument assembly. An owner literal or a returned data record is never
    // reinterpreted as this semantic operation.
    let pool=!owner_literal&&input["kind"]=="source-argument-values";
    if pool&&(input.as_object().is_none_or(|row|row.len()!=2)||input["values"].as_array().is_none()){return Err("E_SEMANTIC_GAP: exact acquired argument value pool required".into());}
    let mut pending=vec![input];let mut paths=BTreeSet::new();let mut projections=BTreeMap::<String,u64>::new();let mut has_literals=false;
    while let Some(value)=pending.pop(){
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: grounded input composition".into());}
        if literal(value)?.is_some(){has_literals=true;continue;}
        if let Some(path)=reference(value)?{paths.insert(path.to_owned());let count=projections.entry(path.to_owned()).or_default();*count=count.checked_add(1).ok_or("E_RESOURCE: grounded input projection count")?;continue;}
        if !owner_literal&&(value.as_object().is_some_and(|fields|fields.len()==1&&fields.contains_key("var"))||
            matches!(value["kind"].as_str(),Some("unresolved-lexical-reference"|"prior-concept-result"))){return Err("E_SEMANTIC_GAP: unresolved acquired concept operand".into());}
        match value{Value::Array(items)=>pending.extend(items),Value::Object(fields)=>pending.extend(fields.values()),_=>{}}
    }
    if paths.is_empty()&&!has_literals&&!pool{
        let pin=digest("control.bound-concept-input",input)?;s.meaning["boundConceptInputDigest"]=json!(pin);return Ok(true);
    }
    let prior=if paths.is_empty(){None}else{Some(prior(s)?)};let mut required=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(8);
    let previous=prior.map(|(_,value)|value);
    for(path,count)in &projections{let value=previous.and_then(|value|value.pointer(path)).ok_or("E_EVIDENCE: previous grounded result projection unavailable")?;
        required=required.saturating_add(crate::cognition::engineering::resident_bytes(value)?.saturating_mul(*count).saturating_mul(8));}
    if required>grant["memoryBytes"].as_u64().unwrap_or(64<<20){s.blocker=json!({"kind":"memory","minimumMemoryBytes":required});return Ok(false);}
    let mut resolved=resolve(input,previous,cancel)?;
    if pool{
        use crate::cognition::engineering::source_projection::{bind_value_pool,ValueBinding};
        let projection=exact_projection(&s.model,&s.meaning["lexeme"],&s.meaning["concept"]).ok_or("E_EVIDENCE: exact source projection unavailable for acquired argument values")?;
        match bind_value_pool(projection,resolved["values"].as_array().ok_or("E_INTEGRITY: acquired argument pool changed")?,grant["memoryBytes"].as_u64().unwrap_or(64<<20).saturating_sub(required),cancel)?{
            ValueBinding::Unique(input)=>resolved=input,
            ValueBinding::Memory(bytes)=>{s.blocker=json!({"kind":"memory","minimumMemoryBytes":required.saturating_add(bytes)});return Ok(false);},
            ValueBinding::Ambiguous=>return Err("E_SEMANTIC_GAP: source argument values have multiple assignments; identify named operands".into()),
            ValueBinding::Incompatible=>return Err("E_SEMANTIC_GAP: source argument values do not fill all required operands".into()),
        }
    }
    let pin=digest("control.bound-concept-input",&resolved)?;
    let receipt=prior.map(|(record,_)|json!({"originalResultSource":record["body"]["source"],"sourceDependencies":record["body"]["sourceDependencies"],
        "valueDigest":record["body"]["valueDigest"],"priorReceiptDigest":record["digest"],"paths":paths,"externalEffectsAuthorized":false}));
    s.meaning["input"]=resolved;s.meaning["boundConceptInputDigest"]=json!(pin);if let Some(row)=receipt{s.meaning["priorGroundedInput"]=row;}Ok(true)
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
