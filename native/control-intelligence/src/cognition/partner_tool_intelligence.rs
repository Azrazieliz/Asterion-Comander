//! Typed discovery and source-bound reasoning across unfamiliar signed app
//! actions. A descriptive schema, provider receipt or derived follow-up never
//! grants action authority, independent outcome truth, or automatic disclosure.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: typed partner {k}"))}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn name(s:&str)->bool{!s.is_empty()&&s.len()<=64&&s.as_bytes()[0].is_ascii_alphabetic()&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b"_.-".contains(&b))}
fn action_name(s:&str)->bool{!s.is_empty()&&s.len()<=80&&s.as_bytes()[0].is_ascii_lowercase()&&s.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b"_.-".contains(&b))}
fn permitted(v:&Value,keys:&[&str])->bool{v.as_object().is_some_and(|m|m.keys().all(|k|keys.contains(&k.as_str())))}
fn stop(c:&AtomicBool)->R<()> {if c.load(Ordering::Acquire){Err("E_CANCELLED: typed partner intelligence".into())}else{Ok(())}}
fn parts(p:&str)->Option<Vec<&str>>{let p=p.strip_prefix('/')?;if p.len()>384{return None;}let a=p.split('/').collect::<Vec<_>>();a.iter().all(|k|name(k)).then_some(a)}
fn field_shape<'a>(mut schema:&'a Value,path:&str)->Option<&'a Value>{for k in parts(path)?{schema=schema["properties"].get(k)?;}Some(schema)}
fn scalar(v:&Value,t:&str)->bool{match t{"string"=>v.as_str().is_some_and(|s|s.encode_utf16().count()<=1024),"integer"=>v.is_i64()||v.is_u64(),"number"=>v.as_f64().is_some_and(f64::is_finite),"boolean"=>v.is_boolean(),"null"=>v.is_null(),_=>false}}
pub(super) fn accepts(v:&Value,s:&Value,depth:u8)->bool{
    if depth>5{return false;}
    let valid=match s["type"].as_str(){
        Some("object")=>v.as_object().zip(s["properties"].as_object()).is_some_and(|(m,p)|{
            m.iter().all(|(k,x)|p.get(k).is_some_and(|f|accepts(x,f,depth+1)))&&
            s["required"].as_array().is_some_and(|r|r.iter().all(|k|k.as_str().is_some_and(|k|m.contains_key(k))))
        }),
        Some("array")=>v.as_array().is_some_and(|a|a.len()>=s["minItems"].as_u64().unwrap_or(0)as usize&&
            a.len()<=s["maxItems"].as_u64().unwrap_or(0)as usize&&a.iter().all(|x|accepts(x,&s["items"],depth+1))),
        Some(t)=>scalar(v,t)&&v.as_str().is_none_or(|x|x.encode_utf16().count()>=s["minLength"].as_u64().unwrap_or(0)as usize&&
            x.encode_utf16().count()<=s["maxLength"].as_u64().unwrap_or(1024)as usize)&&
            v.as_f64().is_none_or(|n|s["minimum"].as_f64().is_none_or(|m|n>=m)&&s["maximum"].as_f64().is_none_or(|m|n<=m)),
        _=>false
    };
    valid&&s.get("enum").is_none_or(|a|a.as_array().is_some_and(|a|a.contains(v)))
}
fn shape(s:&Value,depth:u8,budget:&mut usize)->R<()>{
    if depth>5||*budget==0{return Err("E_RESOURCE: typed partner declarative shape".into());}*budget-=1;
    let typ=st(s,"type")?;
    match typ{
        "object"=>{
            if !permitted(s,&["type","properties","required","additionalProperties"])||s["additionalProperties"]!=false{return Err("E_SCOPE: closed typed partner records only".into());}
            let fields=s["properties"].as_object().filter(|m|m.len()<=20).ok_or("E_TYPE: typed partner record fields")?;
            let required=s["required"].as_array().ok_or("E_TYPE: required partner record roles")?;
            let mut used=BTreeSet::new();
            for r in required{let k=r.as_str().ok_or("E_TYPE: required role")?;if !used.insert(k)||!fields.contains_key(k){return Err("E_TYPE: invalid required partner role".into());}}
            for(k,v)in fields{if !name(k){return Err("E_TYPE: partner field identifier".into());}shape(v,depth+1,budget)?;}
        }
        "array"=>{
            if !permitted(s,&["type","items","minItems","maxItems"])||s["maxItems"].as_u64().is_none_or(|n|n>64)||
                s["minItems"].as_u64().zip(s["maxItems"].as_u64()).is_none_or(|(a,b)|a>b){return Err("E_RESOURCE: typed array limits".into());}
            shape(&s["items"],depth+1,budget)?;
        }
        "integer"|"number"|"boolean"|"string"|"null"=>{
            let mut allowed=vec!["type","enum"];
            if typ=="string"{allowed.extend(["minLength","maxLength"]);}
            if matches!(typ,"integer"|"number"){allowed.extend(["minimum","maximum"]);}
            if !permitted(s,&allowed){return Err("E_TYPE: unsupported typed partner scalar constraints".into());}
            if typ=="string"&&s["minLength"].as_u64().zip(s["maxLength"].as_u64()).is_none_or(|(min,max)|min>max||max>1024){return Err("E_RESOURCE: typed string bounds".into());}
            for k in ["minimum","maximum"]{if let Some(v)=s.get(k){if !scalar(v,typ){return Err("E_TYPE: typed numeric bound".into());}}}
            if s["minimum"].as_f64().zip(s["maximum"].as_f64()).is_some_and(|(a,b)|a>b){return Err("E_TYPE: invalid numeric interval".into());}
            if let Some(v)=s.get("enum"){
                let rows=v.as_array().filter(|a|!a.is_empty()&&a.len()<=20).ok_or("E_RESOURCE: typed enum extent")?;
                let mut seen=BTreeSet::new();for row in rows{if !scalar(row,typ)||!accepts(row,s,depth)||!seen.insert(row.to_string()){return Err("E_TYPE: typed enum value".into());}}
            }
        }
        _=>return Err("E_TYPE: unknown typed data kind".into()),
    }
    Ok(())
}
pub(super) fn validate_contract(v:&Value)->R<()>{
    if !permitted(v,&["schema","input","output","effect_class","follow_up_action","follow_up_bindings"])||v["schema"]!="asterion.partner.typed-action/1"||
        !matches!(v["effect_class"].as_str(),Some("observation"|"action"|"unspecified"))||v["input"]["type"]!="object"||v["output"]["type"]!="object"{
        return Err("E_SCOPE: bounded declared typed partner contract only".into());}
    let mut budget=128;shape(&v["input"],0,&mut budget)?;shape(&v["output"],0,&mut budget)?;
    if let Some(action)=v.get("follow_up_action"){
        if !action.as_str().is_some_and(action_name){return Err("E_TYPE: declared follow-up action".into());}
        let mappings=v["follow_up_bindings"].as_array().filter(|a|a.len()<=20).ok_or("E_TYPE: declared follow-up dataflow")?;
        let mut dest=BTreeSet::new();
        for m in mappings{
            let from=st(m,"fromOutputPath")?;let to=st(m,"toInputPath")?;
            if !permitted(m,&["fromOutputPath","toInputPath"])||field_shape(&v["output"],from).is_none()||parts(to).is_none()||!dest.insert(to){
                return Err("E_SCOPE: malformed declared follow-up dataflow".into());}
        }
    }else if v.get("follow_up_bindings").is_some(){return Err("E_SCOPE: follow-up action missing".into());}
    Ok(())
}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn leaf(p:&str)->&str{p.rsplit('/').next().unwrap_or("")}
fn ports(schema:&Value,path:&str,required:bool,out:&mut Vec<(String,Value,bool)>){
    if schema["type"]=="object"{
        let needed=schema["required"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
        for(k,v)in schema["properties"].as_object().into_iter().flatten(){
            ports(v,&format!("{path}/{k}"),required&&needed.contains(k.as_str()),out);
        }
    }else if !path.is_empty(){out.push((path.into(),schema.clone(),required));}
}
fn assign(root:&mut Value,path:&str,value:Value)->R<()>{
    let p=parts(path).ok_or("E_TYPE: typed payload port path")?;
    let mut at=root;
    for k in &p[..p.len()-1]{at=at.as_object_mut().ok_or("E_TYPE: payload record parent")?.entry((*k).to_owned()).or_insert_with(||json!({}));}
    let m=at.as_object_mut().ok_or("E_TYPE: payload record parent")?;
    if m.get(*p.last().unwrap()).is_some_and(|old|old!=&value){return Err("E_SCOPE: conflicting explicit typed argument".into());}
    m.insert(p.last().unwrap().to_string(),value);Ok(())
}
#[derive(Clone)]
struct SourceField{root:String,scope:String,sha:String,path:String,value:Value}
fn source_role(path:&str)->String{canon(&leaf(path).replace("~1","/").replace("~0","~"))}
fn escaped(k:&str)->String{k.replace('~',"~0").replace('/',"~1")}
/// Traverse all currently selected original records under actual renewable
/// allocation. Store only fields relevant to the advertised native roles;
/// silently truncating the first N sources could incorrectly turn an
/// ambiguous outgoing argument into a unique one.
fn source_fields(q:&Value,roles:&BTreeSet<String>,exact:&BTreeSet<String>,c:&AtomicBool)->R<Vec<SourceField>>{
    if roles.is_empty()&&exact.is_empty(){return Ok(vec![]);}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20)/4;let mut resident=0u64;
    let mut work=q["grant"]["work"].as_u64().or_else(||q["grant"]["steps"].as_u64()).unwrap_or(memory/256);
    let mut out=Vec::new();let mut seen=BTreeSet::new();
    for r in q["sourceObservations"].as_array().into_iter().flatten(){
        stop(c)?;let root=st(r,"sourceId")?;let scope=st(r,"sourceScopeDigest")?;let digest=st(r,"sourceSha256")?;let raw=st(r,"sourceJson")?;
        let raw_resident=(raw.len()as u64).saturating_mul(8);
        if raw_resident>memory.saturating_sub(resident){return Err("E_RESOURCE: original typed argument source requires renewed memory grant".into());}
        if !hex(scope)||!hex(digest)||sha(raw)!=digest||r["originalSourceSelected"]!=true||r["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: exact currently selected typed argument source".into());}
        let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: typed original argument source")?;
        if doc["openapi"].is_string()&&doc["paths"].is_object(){continue;}
        let mut pending=Vec::new();
        if let Some(paths)=r.get("selectedPointers"){
            for p in paths.as_array().ok_or("E_SCOPE: selected typed argument pointers")?{
                let p=p.as_str().ok_or("E_TYPE: selected typed source path")?;pending.push((p.to_owned(),doc.pointer(p).ok_or("E_EVIDENCE: selected field missing")?));
            }
        }else{pending.push((String::new(),&doc));}
        while let Some((path,value))=pending.pop(){
            stop(c)?;if work==0{return Err("E_RESOURCE: typed source role search requires renewed work grant".into());}work-=1;
            if !path.is_empty()&&(roles.contains(&source_role(&path))||exact.contains(&path))&&seen.insert((root.to_owned(),scope.to_owned(),digest.to_owned(),path.clone())){
                let extent=(value.to_string().len()as u64).saturating_mul(8).saturating_add((root.len()+scope.len()+digest.len()+path.len())as u64*4+256);
                resident=resident.saturating_add(extent);if resident.saturating_add(raw_resident)>memory{return Err("E_RESOURCE: typed source role candidates require renewed memory grant".into());}
                out.push(SourceField{root:root.into(),scope:scope.into(),sha:digest.into(),path:path.clone(),value:value.clone()});
            }
            if let Some(m)=value.as_object(){for(k,v)in m.iter().rev(){let next=format!("{path}/{}",escaped(k));if next.len()as u64>memory{return Err("E_RESOURCE: typed source pointer extent".into());}pending.push((next,v));}}
            // An unselected array member is not an independent named
            // object. Arrays remain exact typed values; a host may select
            // particular members using their original JSON pointers.
            if (pending.len()as u64).saturating_mul(128)>memory.saturating_sub(resident).saturating_sub(raw_resident){return Err("E_RESOURCE: typed source traversal frontier".into());}
        }
    }
    Ok(out)
}
fn named_record_ports(s:&Value,p:&str,required:bool,out:&mut Vec<(String,Value,bool)>){
 if s["type"]!="object"{return;}
 if !p.is_empty(){out.push((p.into(),s.clone(),required));}
 let need=s["required"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 for(k,v)in s["properties"].as_object().into_iter().flatten(){named_record_ports(v,&format!("{p}/{k}"),required&&need.contains(k.as_str()),out);}
}
fn role_path(path:&str)->Vec<String>{path.split('/').filter(|v|!v.is_empty()).map(|v|canon(&v.replace("~1","/").replace("~0","~"))).collect()}
fn role_candidates<'a>(fields:&'a[SourceField],path:&str,s:&Value)->Vec<&'a SourceField>{
 let target=role_path(path);let mut rows=fields.iter().filter(|f|source_role(&f.path)==canon(leaf(path))&&accepts(&f.value,s,0)).collect::<Vec<_>>();
 // A complete nested original role correspondence takes precedence over
 // mere equal last names. Distinct matching source records remain distinct.
 let qualified=rows.iter().any(|f|role_path(&f.path).ends_with(&target));
 if qualified{rows.retain(|f|role_path(&f.path).ends_with(&target));}rows
}
fn containing_record_root(source:&str,input:&str)->Option<(String,String)>{
 let dest=input.strip_prefix('/')?.split('/').collect::<Vec<_>>();
 if dest.len()<2{return None;}let original=source.strip_prefix('/')?.split('/').collect::<Vec<_>>();
 if original.len()<dest.len(){return Some((format!("/{}",dest[0]),String::new()));}
 let prefix=&original[..original.len()-dest.len()+1];Some((format!("/{}",dest[0]),format!("/{}",prefix.join("/"))))
}
fn source_witness(f:&SourceField)->Value{json!({"sourceId":f.root,"sourceScopeDigest":f.scope,"sourceSha256":f.sha,
    "originalPointer":f.path,"observedValueSha256":sha(&f.value.to_string()),"disclosureAuthorized":false})}
/// Closed structured actions can derive exact payload candidates from explicit
/// original assignments and unique selected data roles. A proposal is not
/// authority to transmit even if the source was previously reviewed locally.
pub(super) fn prepare_payload(q:&Value,descriptor:&Value,objective:&str,explicit:Option<&Value>,c:&AtomicBool)->R<Value>{
    let contract=&descriptor["typedContract"];validate_contract(contract)?;
    if descriptor["access"]!="reviewed-action"||descriptor["externalEffectsAuthorized"]!=false{
        return Err("E_SCOPE: typed partner action still requires review".into());}
    let schema=&contract["input"];
    let mut payload=explicit.cloned().unwrap_or(json!({}));if !payload.is_object(){return Err("E_TYPE: explicitly supplied typed payload object".into());}
    let mut fields=Vec::new();ports(schema,"",true,&mut fields);let mut records=Vec::new();named_record_ports(schema,"",true,&mut records);
    let roles=fields.iter().chain(&records).filter(|(p,_,required)|*required&&payload.pointer(p).is_none()).map(|(p,_,_)|canon(leaf(p))).collect::<BTreeSet<_>>();
    let observed=source_fields(q,&roles,&BTreeSet::new(),c)?;let mut witnesses=Vec::new();let mut missing=Vec::new();let mut whole=Vec::<String>::new();
    // Bind an exact whole declared source record when possible, keeping
    // its original internal role identity and value correlation intact.
    for(path,shape,required)in records{
        if !required||payload.pointer(&path).is_some()||whole.iter().any(|p|path.strip_prefix(p.as_str()).is_some_and(|s|s.starts_with('/'))){continue;}
        let options=role_candidates(&observed,&path,&shape);
        if options.len()==1{let f=options[0];assign(&mut payload,&path,f.value.clone())?;witnesses.push(json!({"inputPath":path,"basis":"unique exact named current source record","source":source_witness(f),"requiresExplicitDisclosureReview":true,"actualOriginalRecordCorrelationPreserved":true}));whole.push(path);}
        else if options.len()>1{missing.push(json!({"inputPath":path,"shape":shape,"reason":"competing whole original source records","candidateSources":options.iter().map(|f|source_witness(f)).collect::<Vec<_>>()}));whole.push(path);}
    }
    for(path,s,required)in fields{
        if whole.iter().any(|p|path.strip_prefix(p.as_str()).is_some_and(|s|s.starts_with('/'))){continue;}
        stop(c)?;
        if let Some(v)=payload.pointer(&path){
            if !accepts(v,&s,0){missing.push(json!({"inputPath":path,"shape":s,"reason":"explicit owner value does not conform to declared type"}));}
            else{witnesses.push(json!({"inputPath":path,"basis":"exact explicit owner payload","valueSha256":sha(&v.to_string())}));}
            continue;
        }
        // Explicit natural-language assignment must contain an exact field
        // role followed by an independently parseable scalar/JSON literal.
        let mut literals=Vec::new();
        for segment in objective.split([',',';','\n']).flat_map(|s|s.split(" and ")){
            for delimiter in [" set to "," = "," is "]{
                if let Some((a,b))=segment.rsplit_once(delimiter){
                    let named=a.trim().split_whitespace().last().unwrap_or("");
                    if canon(named)==canon(leaf(&path)){
                        if let Ok(v)=serde_json::from_str::<Value>(b.trim().trim_end_matches(['.','!','?'])){if accepts(&v,&s,0){literals.push(v);}}
                    }
                }
            }
        }
        if literals.len()==1{
            assign(&mut payload,&path,literals[0].clone())?;
            witnesses.push(json!({"inputPath":path,"basis":"explicit original named literal","valueSha256":sha(&literals[0].to_string())}));continue;
        }
        if !required{continue;}
        let options=role_candidates(&observed,&path,&s);
        if literals.len()>1||options.len()>1{
            missing.push(json!({"inputPath":path,"shape":s,"reason":"ambiguous selected original argument role","candidateSources":options.iter().map(|f|source_witness(f)).collect::<Vec<_>>() }));continue;
        }
        if let Some(f)=options.first(){
            assign(&mut payload,&path,f.value.clone())?;
            witnesses.push(json!({"inputPath":path,"basis":"unique exact named current source field","source":source_witness(f),"requiresExplicitDisclosureReview":true}));
        }else{missing.push(json!({"inputPath":path,"shape":s,"reason":"required original typed field not established",
            "acquisitionObjective":format!("Obtain the exact owner-authorized value for {} in the advertised partner input contract.",leaf(&path))}));}
    }
    // Distinct selected records are not automatically one compound
    // argument just because their leaf labels happen to match. The owner
    // may explicitly resolve the intended fields; never synthesize a
    // cross-record identity by merging unrelated source values.
    let mut correlations=BTreeMap::<String,Vec<(String,String,String)>>::new();
    for w in &witnesses{let src=&w["source"];let(Some(input),Some(path),Some(root),Some(scope))=(w["inputPath"].as_str(),src["originalPointer"].as_str(),src["sourceId"].as_str(),src["sourceScopeDigest"].as_str())else{continue;};
        if let Some((dest,origin))=containing_record_root(path,input){correlations.entry(dest).or_default().push((root.into(),scope.into(),origin));}
    }
    for(dest,origins)in correlations{if origins.len()>1&&(origins.iter().any(|r|r.2.is_empty())||origins.iter().any(|v|v!=&origins[0])){missing.push(json!({"inputPath":dest,"reason":"correlation of distinct original source fields within this required record is unresolved","actualOriginalSelectedRecordScopes":origins,"requiresExplicitOwnerRecordMapping":true}));}}
    let valid=missing.is_empty()&&accepts(&payload,schema,0);
    if !valid&&missing.is_empty(){missing.push(json!({"reason":"extra or incomplete structured fields","inputShape":schema}));}
    let body=json!({"schema":"asterion.control.typed-partner-payload-proposal/1","originalObjective":objective,"capabilityId":descriptor["id"],
        "authorityRevision":descriptor["authorityRevision"],"descriptorRevision":descriptor["revision"],"typedContractDigest":sha(&contract.to_string()),
        "payload":payload,"sourceBindings":witnesses,"missingArguments":missing,"exactPayloadReadyForOwnerReview":valid,
        "requiresSeparateExactPayloadAndDisclosureReview":true,"externalEffectsAuthorized":false});
    Ok(json!({"body":body,"digest":sha(&body.to_string())}))
}
/// Revalidate any source-derived outgoing argument against the *current*
/// selected original bytes before moving it into the existing action review.
pub(super) fn revalidate_payload(q:&Value,proposal:&Value,c:&AtomicBool)->R<()>{
    let b=&proposal["body"];
    if b["schema"]!="asterion.control.typed-partner-payload-proposal/1"||proposal["digest"]!=sha(&b.to_string())||
        b["externalEffectsAuthorized"]!=false||b["exactPayloadReadyForOwnerReview"]!=true{
        return Err("E_SCOPE: exact typed action payload proposal required".into());
    }
    let exact=b["sourceBindings"].as_array().into_iter().flatten().filter_map(|w|w["source"]["originalPointer"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
    let sources=source_fields(q,&BTreeSet::new(),&exact,c)?;
    for witness in b["sourceBindings"].as_array().into_iter().flatten(){
        if let Some(p)=witness.get("source"){
            let found=sources.iter().find(|f|f.root==p["sourceId"]&&f.scope==p["sourceScopeDigest"]&&f.sha==p["sourceSha256"]&&f.path==p["originalPointer"])
                .ok_or("E_SCOPE: original typed argument source is no longer selected")?;
            if sha(&found.value.to_string())!=st(p,"observedValueSha256")?||b["payload"].pointer(st(witness,"inputPath")?)!=Some(&found.value){
                return Err("E_INTEGRITY: proposed partner argument changed".into());
            }
        }
    }
    Ok(())
}
/// Return declared result roles for tool discovery. The action may change
/// external state regardless of its advertised effect-class label.
pub(super) fn output_candidates(descriptor:&Value,role:&str,shape:&Value)->R<Vec<Value>>{
    let contract=&descriptor["typedContract"];validate_contract(contract)?;
    let wanted=shape["kind"].as_str().or_else(||shape["type"].as_str()).unwrap_or("");
    let mut fields=Vec::new();ports(&contract["output"],"",true,&mut fields);
    Ok(fields.into_iter().filter(|(p,s,_)|canon(leaf(p))==canon(role)&&
        (s["type"]==wanted||s["type"]=="integer"&&wanted=="number"||wanted=="unestablished")).map(|(p,s,required)|{
        json!({"candidateKind":"typed-reviewed-partner-outcome-mechanism","capabilityId":descriptor["id"],
            "package":descriptor["partner"],"action":descriptor["action"],"descriptorRevision":descriptor["revision"],
            "authorityRevision":descriptor["authorityRevision"],"typedContractDigest":sha(&contract.to_string()),
            "declaredResultPath":p,"declaredResultShape":s,"resultFieldDeclaredRequired":required,
            "requiredPayloadShape":contract["input"],"actualResultObserved":false,
            "requiresSeparateExactPayloadReview":true,"externalEffectsAuthorized":false})
    }).collect())
}
pub(super) fn observation(receipt:&Value)->R<Value>{
    if receipt["schema"]!="asterion.control.typed-partner-observation/1"||receipt["providerReportedOnly"]!=true||
        receipt["originalOperationMayHaveExternalEffects"]!=true||receipt["independentOutcomeEvidenceEstablished"]!=false||
        receipt["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: exact host-observed typed partner result required".into());}
    for k in ["authorityRevision","typedContractHostPin","originalPayloadSha256","providerReceiptSha256","typedResultSha256"]{
        if !hex(st(receipt,k)?){return Err("E_INTEGRITY: original typed partner receipt pin".into());}
    }
    let raw=st(receipt,"typedResultJson")?;
    if raw.len()>4096||sha(raw)!=st(receipt,"typedResultSha256")?{return Err("E_INTEGRITY: typed partner result bytes changed".into());}
    let contract=&receipt["typedContract"];validate_contract(contract)?;
    let value:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original typed partner result")?;
    if !accepts(&value,&contract["output"],0){return Err("E_EVIDENCE: actual provider result does not conform to pinned declaration".into());}
    Ok(value)
}
/// Select only exact reviewed output fields for knowledge/skill use, not the
/// whole provider response or its unrelated free-form instructions.
pub(super) fn project_outcome(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let receipt=&q["typedOutcome"];let actual=observation(receipt)?;
    let mut choices=Vec::new();let mut fields=Vec::new();ports(&receipt["typedContract"]["output"],"",true,&mut fields);
    for(path,s,_)in fields{
        if actual.pointer(&path).is_none(){continue;}
        let mut choice=json!({"originalPointer":path,"declaredShape":s,"actualValueAvailable":true,
            "valueNotAutomaticallyRetainedOrDisclosed":true});
        choice["fieldDigest"]=json!(sha(&json!([receipt["requestId"],receipt["typedResultSha256"],choice]).to_string()));choices.push(choice);
    }
    let scope=sha(&json!([receipt["requestId"],receipt["authorityRevision"],receipt["typedResultSha256"],choices]).to_string());
    let Some(selected)=q["selectedFieldDigests"].as_array()else{
        return Ok(json!({"state":"review-typed-partner-result-fields","scopeDigest":scope,"choices":choices,"providerReportedOnly":true,
            "independentOutcomeEvidenceEstablished":false,"externalEffectsAuthorized":false}));
    };
    if q["scopeDigest"]!=scope||selected.is_empty()||selected.len()>64{return Err("E_SCOPE: exact selected typed result fields required".into());}
    let mut projection=json!({});let mut selected_paths=BTreeSet::new();let mut witnesses=Vec::new();
    for pin in selected{
        let row=choices.iter().find(|r|r["fieldDigest"]==*pin).ok_or("E_SCOPE: unreviewed original typed result field")?;
        let ptr=st(row,"originalPointer")?;
        if !selected_paths.insert(ptr){return Err("E_SCOPE: duplicate selected original field".into());}
        let v=actual.pointer(ptr).ok_or("E_EVIDENCE: selected original result field missing")?;
        assign(&mut projection,ptr,v.clone())?;
        witnesses.push(json!({"originalPointer":ptr,"declaredShape":row["declaredShape"],"observedValueSha256":sha(&v.to_string())}));
    }
    let text=projection.to_string();
    let source_root=format!("reviewed-typed-partner:{}",sha(&json!([receipt["package"],receipt["action"],receipt["requestId"],receipt["authorityRevision"],receipt["typedResultSha256"],scope,selected]).to_string()));
    let mut result=json!({"state":"selected-typed-partner-outcome-projection","schema":"asterion.control.selected-typed-partner-observation/1",
        "scopeDigest":scope,"sourceRoot":source_root,"package":receipt["package"],"action":receipt["action"],
        "requestId":receipt["requestId"],"authorityRevision":receipt["authorityRevision"],"typedContractDigest":sha(&receipt["typedContract"].to_string()),
        "originalPayloadSha256":receipt["originalPayloadSha256"],"originalProviderReceiptSha256":receipt["providerReceiptSha256"],
        "originalTypedResultSha256":receipt["typedResultSha256"],"selectedFieldWitnesses":witnesses,"selectedFieldDigests":selected,
        "selectedProjectionJson":text,"selectedProjectionSha256":sha(&text),"providerReportedOnly":true,
        "independentOutcomeEvidenceEstablished":false,"externalEffectsAuthorized":false,"newRetentionAuthorityGranted":false});
    result["projectionDigest"]=json!(sha(&result.to_string()));Ok(result)
}
/// The exact selected projection can enter a pure local learned skill. This
/// verifier does not turn a provider report into source truth or a later grant.
pub(super) fn selected_projection(r:&Value)->R<(Value,BTreeSet<String>)>{
    let mut body=r.clone();
    let digest=body.as_object_mut().and_then(|b|b.remove("projectionDigest")).ok_or("E_INTEGRITY: selected typed result identity")?;
    if digest!=sha(&body.to_string())||r["schema"]!="asterion.control.selected-typed-partner-observation/1"||
        r["providerReportedOnly"]!=true||r["independentOutcomeEvidenceEstablished"]!=false||
        r["externalEffectsAuthorized"]!=false||r["newRetentionAuthorityGranted"]!=false{
        return Err("E_SCOPE: exact selected typed provider result projection required".into());
    }
    let raw=st(r,"selectedProjectionJson")?;
    if raw.len()>4096||sha(raw)!=st(r,"selectedProjectionSha256")?{return Err("E_INTEGRITY: selected provider result bytes changed".into());}
    let expected_root=format!("reviewed-typed-partner:{}",sha(&json!([r["package"],r["action"],r["requestId"],r["authorityRevision"],r["originalTypedResultSha256"],r["scopeDigest"],r["selectedFieldDigests"]]).to_string()));
    if r["sourceRoot"]!=expected_root{return Err("E_INTEGRITY: selected provider source identity changed".into());}
    let value:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: selected typed provider projection")?;
    let mut paths=BTreeSet::new();
    for w in r["selectedFieldWitnesses"].as_array().ok_or("E_TYPE: selected provider field witnesses")?{
        let p=st(w,"originalPointer")?;
        let v=value.pointer(p).ok_or("E_INTEGRITY: selected provider field missing")?;
        if !paths.insert(p.to_owned())||!accepts(v,&w["declaredShape"],0)||sha(&v.to_string())!=st(w,"observedValueSha256")?{
            return Err("E_INTEGRITY: selected provider field evidence changed".into());
        }
    }
    fn covered(v:&Value,p:&str,paths:&BTreeSet<String>)->bool{
        if paths.iter().any(|x|p==x||p.strip_prefix(x.as_str()).is_some_and(|s|s.starts_with('/'))){return true;}
        if let Some(m)=v.as_object(){return m.iter().all(|(k,v)|covered(v,&format!("{p}/{k}"),paths));}false
    }
    if paths.is_empty()||!covered(&value,"",&paths){return Err("E_SCOPE: unselected provider result fields exposed".into());}
    Ok((value,paths))
}
/// Build a fresh follow-up proposal only over an actual selected result and
/// a still uniquely advertised typed action. No declaration approves it.
pub(super) fn follow_up(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let receipt=&q["typedOutcome"];let actual=observation(receipt)?;
    let contract=&receipt["typedContract"];let action=st(contract,"follow_up_action")?;
    let descriptor=&q["followUpDescriptor"];
    if descriptor["partner"]!=receipt["package"]||descriptor["action"]!=action||descriptor["access"]!="reviewed-action"||
        descriptor["authorityRevision"]!=receipt["authorityRevision"]||descriptor["externalEffectsAuthorized"]!=false{
        return Err("E_SCOPE: original declared follow-up capability changed".into());}
    let mut declared=descriptor.clone();
    let revision=declared.as_object_mut().and_then(|d|d.remove("revision")).ok_or("E_INTEGRITY: exact follow-up descriptor revision")?;
    if revision!=sha(&declared.to_string()){return Err("E_INTEGRITY: follow-up descriptor changed".into());}
    let next=&descriptor["typedContract"];validate_contract(next)?;
    let selected=q["selectedOriginalPointers"].as_array().ok_or("E_SCOPE: exact selected outcome fields for follow-up")?;
    let mut payload=json!({});let mut evidence=Vec::new();
    for map in contract["follow_up_bindings"].as_array().ok_or("E_TYPE: original follow-up roles")?{
        let from=st(map,"fromOutputPath")?;let to=st(map,"toInputPath")?;
        if !selected.iter().any(|p|p==from){return Err("E_SCOPE: original result field was not selected for follow-up disclosure".into());}
        let value=actual.pointer(from).ok_or("E_EVIDENCE: original follow-up field missing")?;
        let shape=field_shape(&next["input"],to).ok_or("E_SCOPE: advertised follow-up input role unavailable")?;
        if !accepts(value,shape,0){return Err("E_TYPE: original result does not conform to follow-up input".into());}
        assign(&mut payload,to,value.clone())?;
        evidence.push(json!({"originalRequestId":receipt["requestId"],"originalTypedResultSha256":receipt["typedResultSha256"],
            "fromOutputPath":from,"toInputPath":to,"valueSha256":sha(&value.to_string())}));
    }
    let ready=accepts(&payload,&next["input"],0);
    Ok(json!({"state":if ready{"review-typed-partner-follow-up"}else{"follow-up-typed-inputs-unresolved"},
        "proposal":{"package":descriptor["partner"],"action":action,"expected_authority_revision":descriptor["authorityRevision"],"payload":payload},
        "actualOriginalResultBindings":evidence,"requiresSeparateExactPayloadAndDisclosureReview":true,
        "providerReportedOnly":true,"independentOutcomeEvidenceEstablished":false,"externalEffectsAuthorized":false}))
}
