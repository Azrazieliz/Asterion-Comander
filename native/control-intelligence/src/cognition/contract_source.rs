//! Learn a read-only dataflow from a selected original OpenAPI document. No URL
//! probes, plugin code, example output, external schema resolver or network.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|x|!x.is_empty()).ok_or_else(||format!("E_INPUT: contract {k}"))}
fn scalar(v:&Value,t:&str)->bool{match t{"string"=>v.as_str().is_some_and(|s|!s.is_empty()&&s.len()<=256&&s.chars().all(|c|!c.is_control())),"integer"=>v.is_i64()||v.is_u64(),"number"=>v.is_number(),"boolean"=>v.is_boolean(),_=>false}}
fn schema_type(v:&Value)->Option<&str>{v["type"].as_str().filter(|t|matches!(*t,"string"|"integer"|"number"|"boolean"))}
fn name(s:&str)->bool{!s.is_empty()&&s.len()<=96&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b"_-.".contains(&b))&&s!="."&&s!=".."}
fn part(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn resolve<'a>(doc:&'a Value,v:&'a Value)->Option<(&'a Value,String)>{let mut a=v;let mut r=String::new();for _ in 0..8{if let Some(link)=a["$ref"].as_str(){let key=link.strip_prefix("#/components/schemas/")?;if !name(key)||a.as_object()?.len()!=1{return None}if r.is_empty(){r=link.into()}a=doc.pointer(&link[1..])?;}else if ["allOf","anyOf","oneOf","not","if","else","then","patternProperties","unevaluatedProperties"].iter().any(|k|a.get(*k).is_some()){return None}else{return Some((a,r))}}None}
fn public_base(s:&str)->Option<(&str,&str)>{let rest=s.strip_prefix("https://")?;if rest.contains(['?','#','@','%','\\',':'])||!s.is_ascii(){return None}let host=rest.split('/').next()?;if host.is_empty()||!host.contains('.')||!host.split('.').all(|l|name(l)&&l.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b==b'-')){return None}let origin=&s[..8+host.len()];let suffix=s.strip_prefix(origin)?;if suffix.split('/').filter(|p|!p.is_empty()).any(|p|!name(p))||suffix.contains("//"){return None}Some((origin,s.trim_end_matches('/')))}
#[derive(Clone)]struct Port{key:String,loc:String,typ:String,kind:String}
#[derive(Clone)]struct Field{path:String,name:String,typ:String,kind:String,hint:String}
#[derive(Clone)]struct Get{id:String,path:String,hint:String,ports:Vec<Port>,fields:Vec<Field>,links:Vec<(String,String,String)>}
fn fields(d:&Value,v:&Value,path:&str,key:&str,out:&mut Vec<Field>,depth:u8){if depth>5||out.len()>=64{return}let Some((s,r))=resolve(d,v)else{return};if let Some(t)=schema_type(s){if !path.is_empty(){out.push(Field{path:path.into(),name:key.into(),typ:t.into(),kind:r,hint:s["title"].as_str().unwrap_or("").into()})}return}if s["type"]!="object"{return}if let Some(p)=s["properties"].as_object(){for(k,v)in p.iter().take(64){if name(k){fields(d,v,&format!("{path}/{}",part(k)),k,out,depth+1)}}}}
fn op(d:&Value,path:&str,item:&Value)->Option<Get>{
 if !path.starts_with('/')||path.contains("//")||path.ends_with('/')||path.len()>384||item.get("servers").is_some()||item.get("$ref").is_some(){return None}
 let g=item.get("get")?;let id=g.get("operationId")?.as_str()?;if !name(id)||g["deprecated"]==true||["servers","callbacks","requestBody","$ref"].iter().any(|k|g.get(*k).is_some())||g.get("security").or_else(||d.get("security")).is_some_and(|s|!s.as_array().is_some_and(Vec::is_empty)){return None}
 let mut ports=Vec::new();let mut unique=BTreeSet::new();for obj in [item,g]{if obj.get("parameters").is_some()&&!obj["parameters"].is_array(){return None}for p in obj["parameters"].as_array().into_iter().flatten(){let k=p["name"].as_str()?;let loc=p["in"].as_str()?;if !name(k)||!["path","query"].contains(&loc)||!unique.insert(k)||p.get("style").is_some()||p.get("content").is_some()||p["allowReserved"]==true||p["allowEmptyValue"]==true{return None}if p["required"]!=true{if loc=="path"{return None}continue}let (s,r)=resolve(d,&p["schema"])?;let t=schema_type(s)?;ports.push(Port{key:k.into(),loc:loc.into(),typ:t.into(),kind:r});}}
 if ports.len()>6{return None}let mut used=BTreeSet::new();for v in path[1..].split('/'){if let Some(k)=v.strip_prefix('{').and_then(|v|v.strip_suffix('}')){if !ports.iter().any(|p|p.key==k&&p.loc=="path")||!used.insert(k){return None}}else if !name(v){return None}}if ports.iter().filter(|p|p.loc=="path").count()!=used.len(){return None}
 let res=&g["responses"]["200"];if res.get("$ref").is_some(){return None}let s=&res["content"]["application/json"]["schema"];if resolve(d,s)?.0["type"]!="object"{return None}let mut f=Vec::new();fields(d,s,"","",&mut f,0);if f.is_empty(){return None}
 let mut links=Vec::new();for l in res["links"].as_object().into_iter().flat_map(|x|x.values()).take(64){if l.get("server").is_some()||l.get("requestBody").is_some(){continue}let Some(id)=l["operationId"].as_str().filter(|i|name(i))else{continue};for(k,v)in l["parameters"].as_object().into_iter().flatten().take(16){if !name(k){continue}if let Some(p)=v.as_str().and_then(|v|v.strip_prefix("$response.body#")).filter(|p|f.iter().any(|x|x.path==*p)){links.push((id.into(),k.clone(),p.into()))}}}
 Some(Get{id:id.into(),path:path.into(),hint:g["summary"].as_str().unwrap_or("").chars().take(180).collect(),ports,fields:f,links})
}
pub(super) fn tokens(s:&str)->BTreeSet<String>{let mut out=String::new();let mut lower=false;for c in s.chars(){if lower&&c.is_ascii_uppercase(){out.push(' ')}out.push(if c.is_ascii_alphanumeric(){c.to_ascii_lowercase()}else{' '});lower=c.is_ascii_lowercase()}out.split_whitespace().filter(|s|s.len()>1&&!["the","for","get","and","from","with","that","what","this","find","return","using"].contains(s)).map(str::to_owned).collect()}
struct Inputs{d:Value,base:String,origin:String,data:Value,objective:String,scope:String}
fn inputs(q:&Value)->R<Inputs>{let raw=st(q,"originalContractJson")?;let goal=st(q,"objective")?;let seeds=&q["publicInputs"];if raw.len()>384*1024||goal.len()>1024||hash(raw)!=st(q,"contractSha256")?||!q["sourceReviewPin"].as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))||q["publicInputsDeclared"]!=true||q["externalEffectsAuthorized"]!=false||!seeds.as_object().is_some_and(|v|v.len()<=12&&v.iter().all(|(k,y)|name(k)&&["string","number","boolean"].iter().any(|t|scalar(y,t)))){return Err("E_SCOPE: one reviewed contract, local purpose and explicitly public named inputs required".into())}let d:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original OpenAPI JSON")?;let urls=d["servers"].as_array().filter(|s|s.len()==1).ok_or("E_SCOPE: one public server in the selected document")?;let s=st(&urls[0],"url")?;let (origin,base)=public_base(s).ok_or("E_SCOPE: literal public HTTPS service base required")?;if !d["openapi"].as_str().is_some_and(|s|s.starts_with("3.0.")||s.starts_with("3.1."))||d["paths"].as_object().is_none_or(|p|p.len()>96)||urls[0].get("variables").is_some()||origin!=q["reviewedOrigin"].as_str().unwrap_or(""){return Err("E_SCOPE: reviewed OpenAPI subset and origin".into())}let scope=hash(&json!([q["sourceReviewPin"],q["contractSha256"],goal,seeds,origin]).to_string());Ok(Inputs{base:base.into(),origin:origin.into(),d,data:seeds.clone(),objective:goal.into(),scope})}
fn operations(input:&Inputs)->R<Vec<Get>>{let mut ops=Vec::new();let mut ids=BTreeSet::new();for(k,item)in input.d["paths"].as_object().ok_or("E_TYPE: original paths")?{if let Some(g)=op(&input.d,k,item){if !ids.insert(g.id.clone()){return Err("E_TYPE: duplicate operation identity".into())}ops.push(g)}}Ok(ops)}
// Work backwards from the requested output rather than walking a chain of reachable
// endpoints. Every admitted operation must supply that output or a recursively
// required input. Independent sources are joined through typed response links,
// never merely because their names appear in the objective.
const MAX_OPERATIONS: usize = 8;
const MAX_GRAPH_EDGES: usize = 24;
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Binding {
    PublicInput(String),
    MissingPublicInput(String),
    Response { operation: usize, pointer: String },
}
struct Planner<'a> {
    input: &'a Inputs,
    ops: &'a [Get],
    // Pre-index possible bindings per exact required port. Explicit links outrank
    // component identity, but ambiguity in either selected evidence class fails closed.
    bindings: Vec<Vec<Option<Binding>>>,
}
impl<'a> Planner<'a> {
    fn new(input: &'a Inputs, ops: &'a [Get], allow_missing_public_inputs:bool, c: &AtomicBool) -> R<Self> {
        let mut bindings = Vec::new();
        for (next_ix, next) in ops.iter().enumerate() {
            if c.load(Ordering::Acquire) { return Err("E_CANCELLED: contract dependency planning".into()); }
            let mut ports = Vec::new();
            for p in &next.ports {
                let mut links = BTreeSet::new();
                let mut typed = BTreeSet::new();
                for (prev_ix, prev) in ops.iter().enumerate() {
                    if prev_ix == next_ix { continue; }
                    for f in &prev.fields {
                        if f.typ != p.typ { continue; }
                        let binding = Binding::Response { operation: prev_ix, pointer: f.path.clone() };
                        if prev.links.iter().any(|(target, k, path)| target == &next.id && k == &p.key && path == &f.path) {
                            links.insert(binding.clone());
                        }
                        if !p.kind.is_empty() && p.kind == f.kind { typed.insert(binding); }
                    }
                }
                let candidates = if links.is_empty() { typed } else { links };
                // A public input cannot silently override a declared dependency.
                let selected = match (candidates.len(), input.data.get(&p.key)) {
                    (0, Some(v)) if scalar(v, &p.typ) => Some(Binding::PublicInput(p.key.clone())),
                    (1, None) => candidates.into_iter().next(),
                    (0, None) if allow_missing_public_inputs => Some(Binding::MissingPublicInput(p.key.clone())),
                    _ => None,
                };
                ports.push(selected);
            }
            bindings.push(ports);
        }
        Ok(Self { input, ops, bindings })
    }
    fn visit(&self, ix: usize, active: &mut BTreeSet<usize>, order: &mut Vec<usize>,
             edge_count: &mut usize, c: &AtomicBool) -> R<bool> {
        if c.load(Ordering::Acquire) { return Err("E_CANCELLED: contract dependency planning".into()); }
        if order.contains(&ix) { return Ok(true); }
        if active.len() + order.len() >= MAX_OPERATIONS || !active.insert(ix) {
            return Ok(false); // cycle, or bounded graph too large to review coherently
        }
        for b in &self.bindings[ix] {
            match b {
                Some(Binding::PublicInput(_)|Binding::MissingPublicInput(_)) => {}
                Some(Binding::Response { operation, .. }) => {
                    *edge_count += 1;
                    if *edge_count > MAX_GRAPH_EDGES || !self.visit(*operation, active, order, edge_count, c)? { return Ok(false); }
                }
                None => return Ok(false),
            }
        }
        active.remove(&ix);
        order.push(ix);
        Ok(true)
    }
    fn steps_for(&self, targets: &[usize], c: &AtomicBool) -> R<Option<(Vec<Value>, BTreeMap<usize, usize>)>> {
        let mut order = Vec::new();
        let mut edges = 0;
        for target in targets {
            if !self.visit(*target, &mut BTreeSet::new(), &mut order, &mut edges, c)? { return Ok(None); }
        }
        let mut used_inputs = BTreeSet::new();
        let mut steps = Vec::new();
        let mut positions = BTreeMap::new();
        for (position, ix) in order.into_iter().enumerate() {
            let g = &self.ops[ix];
            let mut params = BTreeMap::new();
            for (p, b) in g.ports.iter().zip(&self.bindings[ix]) {
                let value = match b {
                    Some(Binding::PublicInput(k)) => {
                        used_inputs.insert(k.clone());
                        json!({"source":"publicInput","key":k,"type":p.typ})
                    }
                    Some(Binding::MissingPublicInput(k)) => {
                        json!({"source":"requiredOwnerPublicInput","key":k,"type":p.typ})
                    }
                    Some(Binding::Response { operation, pointer }) => {
                        let source_position = positions.get(operation).ok_or("E_INTEGRITY: dependency order")?;
                        json!({"source":"response","step":source_position,"pointer":pointer,"type":p.typ})
                    }
                    None => return Ok(None),
                };
                params.insert(p.key.clone(), value);
            }
            steps.push(json!({"operationId":g.id,"method":"GET","template":g.path,"parameters":params}));
            positions.insert(ix, position);
        }
        if used_inputs.len() != self.input.data.as_object().unwrap().len() { return Ok(None); }
        Ok(Some((steps, positions)))
    }
}
fn choices(x: &Inputs, ops: &[Get], c: &AtomicBool) -> R<Vec<Value>> {
    let planner = Planner::new(x, ops, false, c)?;
    let terms = tokens(&x.objective);
    let mut out = Vec::new();
    for (ix, g) in ops.iter().enumerate() {
        let relevant: Vec<_> = g.fields.iter().filter_map(|f| {
            let hit = terms.intersection(&tokens(&format!("{} {}", f.name, f.hint))).count();
            (hit > 0).then_some((f, hit))
        }).collect();
        if relevant.is_empty() { continue; }
        let Some((steps, _)) = planner.steps_for(&[ix], c)? else { continue; };
        let oh = terms.intersection(&tokens(&format!("{} {}",g.id,g.hint))).count();
        for (f, hit) in relevant {
            let score = (10 * hit + 2 * oh) as i64 - steps.len() as i64;
            let mut definition = json!({"schema":"asterion.control.source-bound-public-get-definition/1",
                "steps":steps,"output":{"pointer":f.path,"type":f.typ},
                "contractSha256":hash(&x.d.to_string()),"origin":x.origin,
                "externalEffectsAuthorized":false,"approvalCarriedForward":false});
            definition["definitionDigest"] = json!(hash(&definition.to_string()));
            out.push((score, definition));
            if out.len() > 512 { return Err("E_RESOURCE: too many potential outputs; supply a narrower source".into()); }
        }
    }
    // A report may require separate original values without any terminal join API.
    // Admit the bundle only for uniquely named, independently supported fields
    // explicitly present in the objective; retain exact originating observations.
    let mut named = BTreeMap::<String, Vec<(usize, &Field)>>::new();
    for (ix, g) in ops.iter().enumerate() {
        for f in &g.fields {
            let ft = tokens(&f.name);
            if !ft.is_empty() && ft.is_subset(&terms) {
                named.entry(f.name.to_ascii_lowercase()).or_default().push((ix, f));
            }
        }
    }
    if (2..=8).contains(&named.len()) && named.values().all(|v| v.len() == 1) {
        let requested: Vec<_> = named.into_values().map(|v| v[0]).collect();
        let mut targets: Vec<_> = requested.iter().map(|(ix, _)| *ix).collect();
        targets.sort_unstable();
        targets.dedup();
        if targets.len() > 1 {
            if let Some((steps, positions)) = planner.steps_for(&targets, c)? {
                let fields: Vec<_> = requested.iter().map(|(ix, f)| json!({
                    "name": f.name, "step": positions[ix], "pointer": f.path, "type": f.typ,
                })).collect();
                let mut definition = json!({
                    "schema":"asterion.control.source-bound-public-get-definition/1",
                    "steps":steps, "output":{"kind":"observed-field-bundle","fields":fields},
                    "contractSha256":hash(&x.d.to_string()),"origin":x.origin,
                    "externalEffectsAuthorized":false,"approvalCarriedForward":false
                });
                definition["definitionDigest"] = json!(hash(&definition.to_string()));
                out.push((20 * requested.len() as i64 - steps.len() as i64, definition));
            }
        }
    }
    out.sort_by(|a,b| b.0.cmp(&a.0).then_with(|| a.1["definitionDigest"].as_str().cmp(&b.1["definitionDigest"].as_str())));
    Ok(out.into_iter().take(16).map(|p| p.1).collect())
}
/// Discover actual read graphs for a missing goal role without inventing
/// public arguments or granting a read. Symbolic plans are descriptive only;
/// the existing concrete planner must be rerun after owner supplies the exact
/// required public inputs, and every URI still has its own approval.
pub(super) fn symbolic_requirements(q:&Value,c:&AtomicBool)->R<Value>{
    let x=inputs(q)?;
    let ops=operations(&x)?;
    let planner=Planner::new(&x,&ops,true,c)?;
    let goal_tokens=tokens(&x.objective);
    let mut ranked=Vec::new();
    for (ix,op) in ops.iter().enumerate(){
        let relevant:Vec<_>=op.fields.iter().filter_map(|f|{
            let ft=tokens(&format!("{} {}",f.name,f.hint));
            let hit=ft.intersection(&goal_tokens).count();(hit>0).then_some((f,hit))
        }).collect();
        if relevant.is_empty(){continue;}
        let Some((steps,_))=planner.steps_for(&[ix],c)? else{continue};
        let mut missing=BTreeMap::new();
        let mut conflict=false;
        for s in &steps{
            for p in s["parameters"].as_object().into_iter().flatten().map(|(_,v)|v){
                if p["source"]!="requiredOwnerPublicInput"{continue;}
                let key=st(p,"key")?;
                if missing.insert(key,p["type"].clone()).is_some_and(|prior|prior!=p["type"]){conflict=true;break;}
            }
        }
        if conflict{continue;}
        for (f,hit) in relevant{
            let mut view=json!({"schema":"asterion.control.symbolic-original-get-requirements/1",
                "steps":steps,"output":{"fieldName":f.name,"pointer":f.path,"type":f.typ},
                "requiredOwnerPublicInputs":missing,"sourceContractSha256":hash(&x.d.to_string()),"origin":x.origin,
                "concreteReadDefinition":false,"actualNetworkReadAuthorized":false,"externalEffectsAuthorized":false});
            view["requirementsDigest"]=json!(hash(&view.to_string()));
            ranked.push((hit*10,steps.len()+missing.len(),view));
        }
    }
    ranked.sort_by(|a,b|b.0.cmp(&a.0).then_with(||a.1.cmp(&b.1)));
    Ok(json!({"state":"review-symbolic-original-read-requirements","choices":ranked.into_iter().take(16).map(|p|p.2).collect::<Vec<_>>(),
        "externalEffectsAuthorized":false,"actualNetworkReadAuthorized":false}))
}
fn enc(v:&Value)->R<String>{let s=match v{Value::String(s)=>s.clone(),Value::Number(n)=>n.to_string(),Value::Bool(b)=>b.to_string(),_=>return Err("E_TYPE: public argument".into())};if s=="."||s==".."||s.contains(['\\','/'])||s.contains('%'){return Err("E_SCOPE: unambiguous single public argument required".into())}let mut x=String::new();for b in s.bytes(){if b.is_ascii_alphanumeric()||b"-._~".contains(&b){x.push(b as char)}else{x.push_str(&format!("%{b:02X}"))}}Ok(x)}
fn concrete(x:&Inputs,g:&Get,step:&Value,previous:&[Value])->R<Value>{let mut path=g.path.clone();let mut query=Vec::new();let mut exact=BTreeMap::new();for p in &g.ports{let b=&step["parameters"][&p.key];let v=if b["source"]=="publicInput"{x.data.get(&p.key)}else{b["step"].as_u64().and_then(|i|previous.get(i as usize)).and_then(|o|b["pointer"].as_str().and_then(|ptr|o.pointer(ptr)))}.filter(|v|scalar(v,&p.typ)).ok_or("E_EVIDENCE: selected response did not supply the typed next argument")?;let u=enc(v)?;if p.loc=="path"{path=path.replace(&format!("{{{}}}",p.key),&u)}else{query.push(format!("{}={}",p.key,u))}exact.insert(&p.key,v);}let mut url=format!("{}{path}",x.base);if !query.is_empty(){url.push('?');url.push_str(&query.join("&"));}if url.len()>2048{return Err("E_RESOURCE: concrete GET too long".into())}Ok(json!({"method":"GET","url":url,"same_origin":x.origin,"request_digest":hash(&format!("GET\n{}\n{}",x.origin,url)),"disclosedArguments":exact,"operationId":g.id,"requiresSeparateOwnerApproval":true,"robotsPolicyReadAtSameOrigin":true,"credentialsSent":false,"redirectsFollowed":false,"externalEffectsAuthorized":false}))}
fn original(w:&Value,read:&Value)->R<Value>{let r=w.get("observation").unwrap_or(w);let raw=st(r,"payloadJson")?;if raw.len()>155000||r["schema"]!="asterion.control.integration-observation/1"||r["capability"]!="contract.public_json_read"||r["access"]!="public-source-read"||r["externalEffectsAuthorized"]!=false||r["generalTruthEstablished"]!=false||r["observedOnly"]!=true||r["payloadSha256"]!=hash(raw){return Err("E_SCOPE: actual reviewed worker original required".into())}let p:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: worker original envelope")?;let doc=st(&p,"responseText")?;if p!=r["payload"]||p["schema"]!="asterion.control.reviewed-get-original/1"||p["method"]!="GET"||p["url"]!=read["url"]||p["origin"]!=read["same_origin"]||p["requestSha256"]!=read["request_digest"]||p["credentialsSent"]!=false||p["redirectsFollowed"]!=false||p["externalEffectsAuthorized"]!=false||p["furtherReadsAuthorized"]!=false||p["observedOnly"]!=true||doc.len()>65536||hash(doc)!=st(&p,"responseSha256")?{return Err("E_INTEGRITY: original HTTP facts or review changed".into())}let obj:Value=serde_json::from_str(doc).map_err(|_|"E_TYPE: admitted original JSON")?;if !obj.is_object(){return Err("E_TYPE: admitted object required".into())}Ok(obj)}
pub(crate) fn step(q:&Value,c:&AtomicBool)->R<Value>{let x=inputs(q)?;let ops=operations(&x)?;let candidates=choices(&x,&ops,c)?;if q["selectedDefinition"].is_null(){return Ok(json!({"state":"review-source-derived-read-definitions","scopeDigest":x.scope,"choices":candidates,"constructionBasis":"declared response link or unique named component; original public inputs","originalServiceContacted":false,"readAuthorized":false,"externalEffectsAuthorized":false}))}let definition=candidates.iter().find(|p|p==&&q["selectedDefinition"]).ok_or("E_SCOPE: no current reviewed source-derived definition")?;let steps=definition["steps"].as_array().ok_or("E_TYPE: route")?;let history=q["observations"].as_array().ok_or("E_TYPE: prior separately approved observations")?;if history.len()>steps.len(){return Err("E_SCOPE: unexpected extra read".into())};let mut prev=Vec::new();let mut receipt_pins=Vec::new();for(i,s)in steps.iter().enumerate(){let g=ops.iter().find(|g|s["operationId"]==g.id).ok_or("E_SCOPE: definition source changed")?;let exact=concrete(&x,g,s,&prev)?;if let Some(w)=history.get(i){if w["approvedConcreteRead"]!=exact{return Err("E_SCOPE: previous concrete GET review changed".into())}prev.push(original(w,&exact)?);receipt_pins.push(w["observation"]["payloadSha256"].clone())}else{return Ok(json!({"state":"review-one-concrete-public-get","scopeDigest":x.scope,"sourceBoundReadDefinition":definition,"stepIndex":i,"priorObservationDigests":receipt_pins,"nextRead":exact,"newNetworkReadExecuted":false,"externalEffectsAuthorized":false}))}}
 let out = &definition["output"];
 let (val, evidence) = if out["kind"] == "observed-field-bundle" {
     let mut values = BTreeMap::new();
     let mut evidence = BTreeMap::new();
     for f in out["fields"].as_array().ok_or("E_INTEGRITY: expected selected output fields")? {
         let ix = f["step"].as_u64().ok_or("E_INTEGRITY: output source step")? as usize;
         let pointer = st(f,"pointer")?;
         let name = st(f,"name")?;
         let v = prev.get(ix).and_then(|p|p.pointer(pointer)).filter(|y|scalar(y,f["type"].as_str().unwrap_or("")))
             .ok_or("E_EVIDENCE: required original typed output not observed")?;
         values.insert(name, v);
         evidence.insert(name, json!({"step":ix,"pointer":pointer,"sourceReceiptDigest":receipt_pins[ix]}));
     }
     (json!(values), json!(evidence))
 } else {
     let val=prev.last().and_then(|p|p.pointer(out["pointer"].as_str()?)).filter(|y|scalar(y,out["type"].as_str().unwrap_or("")))
         .ok_or("E_EVIDENCE: required original typed output not observed")?;
     (val.clone(),json!({"step":prev.len()-1,"pointer":out["pointer"],"sourceReceiptDigest":receipt_pins.last()}))
 };
 let mut result = json!({"state":"observed-original-service-result","scopeDigest":x.scope,"sourceBoundReadDefinition":definition,
     "selectedOriginalValue":val,"sourceReceiptDigests":receipt_pins,"observedOnly":true,"sourceTruthIndependentlyEstablished":false,
     "automaticallyReusableAuthority":false,"externalEffectsAuthorized":false});
 // Preserve the established single-result shape for existing retained Work.
 if out["kind"] == "observed-field-bundle" { result["fieldEvidence"] = evidence; }
 Ok(result)
}
