//! Learn a read-only dataflow from a selected original OpenAPI document. No URL
//! probes, plugin code, example output, external schema resolver or network.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
use super::source_native_goal_role_relevance as contract_goal_role_semantics;
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|x|!x.is_empty()).ok_or_else(||format!("E_INPUT: contract {k}"))}
fn scalar(v:&Value,t:&str)->bool{match t{"string"=>v.as_str().is_some_and(|s|!s.is_empty()&&s.len()<=256&&s.chars().all(|c|!c.is_control())),"integer"=>v.is_i64()||v.is_u64(),"number"=>v.is_number(),"boolean"=>v.is_boolean(),_=>false}}
/// The exact reviewed original response schema is revalidated before any
/// output projection. A structured observation remains a JSON object or
/// collection, rather than being reduced to one arbitrary scalar field.
fn observed_type(v:&Value,t:&str)->bool{match t{"object"=>v.is_object(),"array"=>v.is_array(),"string"=>v.is_string(),_=>scalar(v,t)}}
fn output_field(f:&Field)->Value{let mut result=json!({"pointer":f.path,"type":f.typ});if f.path.is_empty(){result["fieldName"]=json!(f.name);}result}
fn schema_type(v:&Value)->Option<&str>{v["type"].as_str().filter(|t|matches!(*t,"string"|"integer"|"number"|"boolean"))}
fn name(s:&str)->bool{!s.is_empty()&&s.len()<=96&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b"_-.".contains(&b))&&s!="."&&s!=".."}
fn part(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
struct ReadInventory{work:u64,memory:u64,exhausted:bool}
impl ReadInventory{fn charge(&mut self,work:u64,bytes:u64)->bool{if work>self.work||bytes>self.memory{self.exhausted=true;return false;}self.work-=work;self.memory-=bytes;true}}
fn resolve<'a>(doc:&'a Value,v:&'a Value,budget:&mut ReadInventory)->Option<(&'a Value,String)>{let mut a=v;let mut r=String::new();let mut seen=BTreeSet::new();loop{if !budget.charge(1,0){return None;}if let Some(link)=a["$ref"].as_str(){let key=link.strip_prefix("#/components/schemas/")?;if key.is_empty()||a.as_object()?.len()!=1||!seen.insert(link){return None;}if r.is_empty(){r=link.into();}a=doc.pointer(&link[1..])?;}else if ["allOf","anyOf","oneOf","not","if","else","then","patternProperties","unevaluatedProperties"].iter().any(|k|a.get(*k).is_some()){return None;}else{return Some((a,r));}}}
/// Resolve an original local OpenAPI component declaration separately
/// from its schema. No remote reference, alternate server, or ambiguous
/// sibling declaration becomes an implicit permission or source route.
fn component<'a>(doc:&'a Value,mut node:&'a Value,kind:&str,budget:&mut ReadInventory)->Option<&'a Value>{
 let prefix=format!("#/components/{kind}/");let mut seen=BTreeSet::new();
 while let Some(reference)=node["$ref"].as_str(){if !budget.charge(1,reference.len()as u64+32)||!reference.starts_with(&prefix)||reference.len()==prefix.len()||node.as_object()?.len()!=1||!seen.insert(reference){return None;}node=doc.pointer(&reference[1..])?;}
 node.is_object().then_some(node)
}
fn public_base(s:&str)->Option<(&str,&str)>{let rest=s.strip_prefix("https://")?;if rest.contains(['?','#','@','%','\\',':'])||!s.is_ascii(){return None}let host=rest.split('/').next()?;if host.is_empty()||!host.contains('.')||!host.split('.').all(|l|name(l)&&l.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b==b'-')){return None}let origin=&s[..8+host.len()];let suffix=s.strip_prefix(origin)?;if suffix.split('/').filter(|p|!p.is_empty()).any(|p|!name(p))||suffix.contains("//"){return None}Some((origin,s.trim_end_matches('/')))}
#[derive(Clone)]struct Port{key:String,loc:String,typ:String,kind:String,original_schema:Value}
#[derive(Clone)]struct Field{path:String,name:String,typ:String,kind:String,hint:String}
#[derive(Clone)]struct Get{id:String,path:String,hint:String,ports:Vec<Port>,fields:Vec<Field>,links:Vec<(String,String,String)>,original_response_schema:Value}
fn fields(d:&Value,v:&Value,path:&str,key:&str,out:&mut Vec<Field>,budget:&mut ReadInventory){
 let mut stack=vec![(v,path.to_owned(),key.to_owned(),BTreeSet::<String>::new())];
 while let Some((v,path,key,mut active))=stack.pop(){if !budget.charge(1,path.len().saturating_add(32)as u64){return;}let Some((shape,reference))=resolve(d,v,budget)else{continue;};
  if !reference.is_empty()&&!active.insert(reference.clone()){continue;}
  if let Some(t)=schema_type(shape){if !path.is_empty(){let hint=shape["title"].as_str().unwrap_or("");if !budget.charge(1,(path.len()+key.len()+reference.len()+hint.len()+96)as u64){return;}out.push(Field{path,name:key,typ:t.into(),kind:reference,hint:hint.into()});}continue;}
  if let Some(kind)=shape["type"].as_str().filter(|v|matches!(*v,"object"|"array")){
    if !path.is_empty(){let hint=shape["title"].as_str().unwrap_or("");if !budget.charge(1,(path.len()+key.len()+reference.len()+hint.len()+96)as u64){return;}out.push(Field{path:path.clone(),name:key.clone(),typ:kind.into(),kind:reference,hint:hint.into()});}
  }
  if shape["type"]!="object"{continue;}for(k,child)in shape["properties"].as_object().into_iter().flatten().rev(){stack.push((child,format!("{path}/{}",part(k)),k.clone(),active.clone()));}
 }
}
/// A simple record fast path remains available, but an original nested
/// conjunctive/alternative type declaration must also reach the complete
/// shared schema derivation. Local references are followed by identity;
/// remote references never become implicit fetches.
fn contains_composed_schema(doc:&Value,root:&Value,budget:&mut ReadInventory,c:&AtomicBool)->Option<bool>{
 let mut stack=vec![root];let mut seen=BTreeSet::<String>::new();
 while let Some(node)=stack.pop(){if c.load(Ordering::Acquire)||!budget.charge(1,0){return None;}if ["allOf","oneOf","anyOf"].iter().any(|k|node.get(*k).is_some())||node["type"].is_array(){return Some(true);}
    if let Some(reference)=node["$ref"].as_str(){let Some(pointer)=reference.strip_prefix('#').filter(|v|v.starts_with('/'))else{return Some(true);};if seen.insert(reference.into()){if let Some(original)=doc.pointer(pointer){stack.push(original);}else{return Some(true);}}}
    if let Some(children)=node["properties"].as_object(){stack.extend(children.values());}if let Some(item)=node.get("items"){if item.is_object(){stack.push(item);}else if item.is_array(){return Some(true);}}
 }Some(false)
}
fn op(d:&Value,path:&str,item:&Value,public_inputs:&Value,budget:&mut ReadInventory,c:&AtomicBool)->Option<Get>{
 if c.load(Ordering::Acquire)||!budget.charge(1,path.len()as u64+64){return None;}
 if !path.starts_with('/')||path.contains("//")||path.ends_with('/')||path.len()>384||item.get("servers").is_some()||item.get("$ref").is_some(){return None}
 let g=item.get("get")?;let id=g.get("operationId")?.as_str()?;if !name(id)||g["deprecated"]==true||["servers","callbacks","requestBody","$ref"].iter().any(|k|g.get(*k).is_some())||g.get("security").or_else(||d.get("security")).is_some_and(|s|!s.as_array().is_some_and(Vec::is_empty)){return None}
 // The operation's exact local parameter declaration overrides the
 // matching path-level (name, location) entry; duplicate definitions in
 // the same original scope remain ambiguous.
 let mut declarations=BTreeMap::<(String,String),&Value>::new();let mut original_order=Vec::new();for obj in [item,g]{
  if obj.get("parameters").is_some()&&!obj["parameters"].is_array(){return None;}let mut unique=BTreeSet::new();
  for raw in obj["parameters"].as_array().into_iter().flatten(){let p=component(d,raw,"parameters",budget)?;let k=p["name"].as_str()?;let loc=p["in"].as_str()?;if !name(k)||!["path","query"].contains(&loc)||!unique.insert((k,loc))||p.get("style").is_some()||p.get("content").is_some()||p["allowReserved"]==true||p["allowEmptyValue"]==true{return None;}let identity=(k.to_owned(),loc.to_owned());if !declarations.contains_key(&identity){original_order.push(identity.clone());}declarations.insert(identity,p);}
 }
 let mut ports=Vec::new();for(k,loc)in original_order{let p=declarations.get(&(k.clone(),loc.clone())).copied()?;
  if p["required"]!=true{
    if loc=="path"{return None;}
    // Optional source parameters become current typed roles only when the
    // owner supplied that exact named public input. No guessed defaults,
    // silently disclosed filter, or implicit pagination read is introduced.
    if public_inputs.get(&k).is_none(){continue;}
  }
  let original=&p["schema"];let(kind,reference)=if let Some((s,r))=resolve(d,original,budget).and_then(|(s,r)|schema_type(s).map(|t|(t.to_owned(),r))){(s,r)}else{
   let grant=json!({"work":budget.work,"memoryBytes":budget.memory});let(t,used,retained)=match super::contract_schema::declared_scalar_kind(d,original,&grant,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{budget.exhausted=true;return None;},Err(_)=>return None};if !budget.charge(used,retained){return None;}(t?,original["$ref"].as_str().unwrap_or("").to_owned())
  };if !budget.charge(1,super::engineering::resident_bytes(original).ok()?.saturating_mul(2)){return None;}ports.push(Port{key:k,loc,typ:kind,kind:reference,original_schema:original.clone()});
 }
 let mut names=BTreeSet::new();if ports.iter().any(|p|!names.insert(p.key.clone())){return None;}
 let mut used=BTreeSet::new();for v in path[1..].split('/'){if let Some(k)=v.strip_prefix('{').and_then(|v|v.strip_suffix('}')){if !ports.iter().any(|p|p.key==k&&p.loc=="path")||!used.insert(k){return None}}else if !name(v){return None}}if ports.iter().filter(|p|p.loc=="path").count()!=used.len(){return None}
 let res=component(d,&g["responses"]["200"],"responses",budget)?;let s=&res["content"]["application/json"]["schema"];let mut f=Vec::new();let direct=resolve(d,s,budget).filter(|(shape,_)|matches!(shape["type"].as_str(),Some("object"|"array")));
 if let Some((shape,reference))=&direct{
    // The empty JSON pointer is the exact original structured response,
    // not a guessed wrapper. Its role comes from the original declaration.
    let label=shape["title"].as_str().filter(|v|!v.is_empty()).unwrap_or(id);let hint=g["summary"].as_str().unwrap_or("");
    if !budget.charge(1,(label.len()+hint.len()+reference.len()+96)as u64){return None;}f.push(Field{path:String::new(),name:label.into(),typ:shape["type"].as_str()?.into(),kind:reference.to_string(),hint:hint.into()});
    if shape["type"]=="object"{fields(d,s,"","",&mut f,budget);}
 }
 if direct.is_none()||contains_composed_schema(d,s,budget,c)?{
    let grant=json!({"work":budget.work,"memoryBytes":budget.memory});match super::contract_schema::declared_response_projections_with_root(d,s,&grant,c){
       Ok((projections,used,retained))=>{if !budget.charge(used,retained){return None;}for p in projections{
          if p.body["op"]!="input"||!matches!(p.output_kind.as_str(),"string"|"integer"|"number"|"boolean"|"object"|"array")||f.iter().any(|r|r.path==p.path&&r.typ==p.output_kind){continue;}
          let (key,hint)=if p.path.is_empty(){(id.to_owned(),g["summary"].as_str().unwrap_or("").to_owned())}else{(p.path.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~"),String::new())};
          let reference=if p.refs.len()==1{p.refs.into_iter().next().unwrap_or_default()}else{String::new()};f.push(Field{path:p.path,name:key,typ:p.output_kind,kind:reference,hint});
       }},
       Err(e)if e.starts_with("E_RESOURCE")=>{budget.exhausted=true;return None;},Err(_)=>return None,
    }
 }if f.is_empty(){return None}
 let mut links=Vec::new();for l in res["links"].as_object().into_iter().flat_map(|x|x.values()){if !budget.charge(1,64){return None;}if l.get("server").is_some()||l.get("requestBody").is_some(){continue}let Some(id)=l["operationId"].as_str().filter(|i|name(i))else{continue};for(k,v)in l["parameters"].as_object().into_iter().flatten(){if !budget.charge(1,32){return None;}if !name(k){continue}if let Some(p)=v.as_str().and_then(|v|v.strip_prefix("$response.body#")).filter(|p|f.iter().any(|x|x.path==*p)){links.push((id.into(),k.clone(),p.into()))}}}
 if !budget.charge(1,super::engineering::resident_bytes(s).ok()?.saturating_mul(2)){return None;}Some(Get{id:id.into(),path:path.into(),hint:g["summary"].as_str().unwrap_or("").chars().take(180).collect(),ports,fields:f,links,original_response_schema:s.clone()})
}
pub(super) fn tokens(s:&str)->BTreeSet<String>{let mut out=String::new();let mut lower=false;for c in s.chars(){if lower&&c.is_uppercase(){out.push(' ')}if c.is_alphanumeric(){out.extend(c.to_lowercase());}else{out.push(' ');}lower=c.is_lowercase()}out.split_whitespace().filter(|s|s.len()>1&&!["the","for","get","and","from","with","that","what","this","find","return","using"].contains(s)).map(str::to_owned).collect()}
struct Inputs{d:Value,base:String,origin:String,reviewed_server:Option<String>,data:Value,objective:String,scope:String,contract_pin:String,work:u64,memory:u64}
fn inputs(q:&Value)->R<Inputs>{let raw=st(q,"originalContractJson")?;let goal=st(q,"objective")?;let seeds=&q["publicInputs"];let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let work=q["grant"]["work"].as_u64().unwrap_or(10000);if (raw.len()as u64).saturating_mul(6)>memory||(goal.len()as u64).saturating_mul(256)>memory||hash(raw)!=st(q,"contractSha256")?||!q["sourceReviewPin"].as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))||q["publicInputsDeclared"]!=true||q["externalEffectsAuthorized"]!=false||!seeds.as_object().is_some_and(|v|(v.len()as u64).saturating_mul(512)<=memory&&v.iter().all(|(k,y)|name(k)&&["string","number","boolean"].iter().any(|t|scalar(y,t)))){return Err("E_SCOPE: one reviewed contract, local purpose and explicitly public named inputs required".into())}let d:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original OpenAPI JSON")?;let urls=d["servers"].as_array().filter(|s|!s.is_empty()).ok_or("E_SCOPE: original declared public service servers")?;
 let reviewed_origin=st(q,"reviewedOrigin")?;
 let selected=q["reviewedServerUrl"].as_str();
 let mut candidates=BTreeMap::<String,(&str,&str)>::new();
 for row in urls{if row.get("variables").is_some(){continue;}let Some(url)=row["url"].as_str()else{continue;};let Some((origin,base))=public_base(url)else{continue;};if origin!=reviewed_origin||selected.is_some_and(|v|v!=url){continue;}candidates.insert(url.to_owned(),(origin,base));}
 if candidates.len()!=1{return Err("E_SCOPE: original reviewed service server ambiguity or unavailable exact server".into());}
 let (server,(origin,base))=candidates.into_iter().next().unwrap();
 if !d["openapi"].as_str().is_some_and(|s|s.starts_with("3.0.")||s.starts_with("3.1."))||d["paths"].as_object().is_none(){return Err("E_SCOPE: reviewed OpenAPI subset and origin".into());}
 let reviewed_server=(urls.len()>1).then_some(server);
 let scope=if let Some(server)=&reviewed_server{hash(&json!([q["sourceReviewPin"],q["contractSha256"],goal,seeds,origin,server]).to_string())}else{hash(&json!([q["sourceReviewPin"],q["contractSha256"],goal,seeds,origin]).to_string())};let contract_pin=hash(&d.to_string());let retained=super::engineering::resident_bytes(&d)?.saturating_add(super::engineering::resident_bytes(seeds)?).saturating_mul(2);let memory=memory.checked_sub(retained).ok_or("E_RESOURCE: original service source inventory does not fit memory")?;Ok(Inputs{base:base.into(),origin:origin.into(),reviewed_server,d,data:seeds.clone(),objective:goal.into(),scope,contract_pin,work,memory})}
fn operations(input:&mut Inputs,c:&AtomicBool)->R<Vec<Get>>{let mut ops=Vec::new();let mut ids=BTreeSet::new();let inventory_memory=input.memory/4;let initial_work=input.work;let mut budget=ReadInventory{work:initial_work,memory:inventory_memory,exhausted:false};for(k,item)in input.d["paths"].as_object().ok_or("E_TYPE: original paths")?{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original service operation inventory".into());}if let Some(g)=op(&input.d,k,item,&input.data,&mut budget,c){if !ids.insert(g.id.clone()){return Err("E_TYPE: duplicate operation identity".into())}ops.push(g)}if budget.exhausted{return Err("E_RESOURCE: original service operation inventory requires a larger current source grant".into());}}input.work=budget.work;input.memory=input.memory.saturating_sub(inventory_memory.saturating_sub(budget.memory));Ok(ops)}
// Work backwards from the requested output rather than walking a chain of reachable
// endpoints. Every admitted operation must supply that output or a recursively
// required input. Independent sources are joined through typed response links,
// never merely because their names appear in the objective.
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
    // component identity. Competing declared dependencies remain distinct
    // graph alternatives, never an automatically selected concrete read.
    bindings: Vec<Vec<Vec<Binding>>>,
    remaining:std::cell::Cell<u64>,
}
impl<'a> Planner<'a> {
    fn new(input: &'a Inputs, ops: &'a [Get], allow_missing_public_inputs:bool, c: &AtomicBool) -> R<Self> {
        let remaining=std::cell::Cell::new(input.work);
        let charge=|n:u64|->R<()>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: contract dependency planning".into());}let next=remaining.get().checked_sub(n).ok_or("E_RESOURCE: original source dependency inventory requires continuation")?;remaining.set(next);Ok(())};
        let mut typed_index=BTreeMap::<(String,String),Vec<Binding>>::new();
        let mut explicit_index=BTreeMap::<(String,String,String),Vec<Binding>>::new();
        let mut index_bytes=0u64;
        for(prev_ix,prev)in ops.iter().enumerate(){charge(1)?;
         let by_path=prev.fields.iter().map(|f|(f.path.as_str(),f)).collect::<BTreeMap<_,_>>();
         for f in &prev.fields{charge(1)?;if f.kind.is_empty(){continue;}index_bytes=index_bytes.saturating_add((f.kind.len()+f.typ.len()+f.path.len()+96)as u64);typed_index.entry((f.kind.clone(),f.typ.clone())).or_default().push(Binding::Response{operation:prev_ix,pointer:f.path.clone()});}
         for(target,key,path)in &prev.links{charge(1)?;if let Some(f)=by_path.get(path.as_str()){index_bytes=index_bytes.saturating_add((target.len()+key.len()+f.typ.len()+path.len()+96)as u64);explicit_index.entry((target.clone(),key.clone(),f.typ.clone())).or_default().push(Binding::Response{operation:prev_ix,pointer:path.clone()});}}
         if index_bytes>input.memory/4{return Err("E_RESOURCE: original source typed dependency index exceeds current memory grant".into());}
        }
        let mut bindings=Vec::new();
        for(next_ix,next)in ops.iter().enumerate(){charge(1)?;let mut ports=Vec::new();
         for p in &next.ports{charge(1)?;let links=explicit_index.get(&(next.id.clone(),p.key.clone(),p.typ.clone()));let typed=typed_index.get(&(p.kind.clone(),p.typ.clone()));
          let mut collect=|rows:Option<&Vec<Binding>>|->R<BTreeSet<Binding>>{let mut result=BTreeSet::new();for b in rows.into_iter().flatten(){charge(1)?;if matches!(b,Binding::Response{operation,..}if *operation!=next_ix){result.insert(b.clone());}}Ok(result)};
          let mut candidates=collect(links)?;if candidates.is_empty()&&!p.kind.is_empty(){candidates=collect(typed)?;}
          // Explicit owner public input cannot override a real source edge.
          let public_valid=if let Some(v)=input.data.get(&p.key){let mut available=remaining.get();let status=if scalar(v,&p.typ){super::contract_schema::matches_declared_value(&input.d,&p.original_schema,v,&mut available,c)?}else{Some(false)};remaining.set(available);status==Some(true)}else{false};
          let selected=match(candidates.len(),input.data.get(&p.key)){(0,Some(_))if public_valid=>vec![Binding::PublicInput(p.key.clone())],(0,None)if allow_missing_public_inputs=>vec![Binding::MissingPublicInput(p.key.clone())],(n,None)if n>0=>candidates.into_iter().collect::<Vec<_>>(),_=>vec![]};index_bytes=index_bytes.saturating_add((selected.len()as u64).saturating_mul(96));if index_bytes>input.memory/4{return Err("E_RESOURCE: original source dependency alternatives exceed current memory grant".into());}
          ports.push(selected);
         }bindings.push(ports);
        }
        Ok(Self{input,ops,bindings,remaining})
    }
    fn charge(&self,n:u64,c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: contract dependency planning".into());}self.remaining.set(self.remaining.get().checked_sub(n).ok_or("E_RESOURCE: actual original service dependency search needs continuation")?);Ok(())}
    fn order(&self,targets:&[usize],chosen:&BTreeMap<(usize,usize),Binding>,c:&AtomicBool)->R<Option<Vec<usize>>>{
        let mut order=Vec::new();let mut emitted=BTreeSet::new();let mut active=BTreeSet::new();let mut stack=targets.iter().rev().map(|i|(*i,false)).collect::<Vec<_>>();
        while let Some((ix,finished))=stack.pop(){
         self.charge(1,c)?;if emitted.contains(&ix){continue;}if finished{active.remove(&ix);emitted.insert(ix);order.push(ix);continue;}
         if !active.insert(ix){return Ok(None);}let bindings=self.bindings.get(ix).ok_or("E_INTEGRITY: original service dependency identity")?;stack.push((ix,true));
         for pi in (0..bindings.len()).rev(){self.charge(1,c)?;match chosen.get(&(ix,pi)){
          Some(Binding::PublicInput(_)|Binding::MissingPublicInput(_))=>{},
          Some(Binding::Response{operation,..})=>{if active.contains(operation){return Ok(None);}if !emitted.contains(operation){stack.push((*operation,false));}},
          None=>return Ok(None)
         }}
         if ((stack.len()+active.len()+emitted.len())as u64).saturating_mul(64)>self.input.memory/4{return Err("E_RESOURCE: original native service graph needs greater memory".into());}
        }Ok(Some(order))
    }
    fn materialize(&self,targets:&[usize],chosen:&BTreeMap<(usize,usize),Binding>,c:&AtomicBool)->R<Option<(Vec<Value>,BTreeMap<usize,usize>)>>{
        let Some(order)=self.order(targets,chosen,c)?else{return Ok(None);};
        let mut used_inputs=BTreeSet::new();let mut steps=Vec::new();let mut positions=BTreeMap::new();
        for(position,ix)in order.into_iter().enumerate(){
         self.charge(1,c)?;let g=&self.ops[ix];let mut params=BTreeMap::new();
         for(pi,p)in g.ports.iter().enumerate(){
          let value=match chosen.get(&(ix,pi)){
           Some(Binding::PublicInput(k))=>{used_inputs.insert(k.clone());json!({"source":"publicInput","key":k,"type":p.typ})},
           Some(Binding::MissingPublicInput(k))=>json!({"source":"requiredOwnerPublicInput","key":k,"type":p.typ}),
           Some(Binding::Response{operation,pointer})=>{let source_position=positions.get(operation).ok_or("E_INTEGRITY: dependency order")?;json!({"source":"response","step":source_position,"pointer":pointer,"type":p.typ})},
           None=>return Ok(None)
          };
          params.insert(p.key.clone(),value);
         }
         steps.push(json!({"operationId":g.id,"method":"GET","template":g.path,"parameters":params}));positions.insert(ix,position);
        }
        if used_inputs.len()!=self.input.data.as_object().unwrap().len(){return Ok(None);}
        Ok(Some((steps,positions)))
    }
    /// Solve the complete dependency assignment, not simply the first port
    /// that has a unique producer. Cycles, missing requirements and surplus
    /// owner inputs invalidate a particular graph, not unrelated choices.
    /// No path discovered here carries concrete network authorization.
    fn steps_for(&self,targets:&[usize],c:&AtomicBool)->R<Vec<(Vec<Value>,BTreeMap<usize,usize>)>>{
        type Assignment=BTreeMap<(usize,usize),Binding>;
        let mut frontier=vec![(targets.iter().copied().collect::<BTreeSet<_>>(),Assignment::new())];
        let mut plans=Vec::new();let mut seen=BTreeSet::new();let mut retained=0u64;let mut frontier_bytes=0u64;
        while let Some((required,chosen))=frontier.pop(){
         self.charge(1,c)?;frontier_bytes=frontier_bytes.saturating_sub((required.len()as u64).saturating_mul(64)+(chosen.len()as u64).saturating_mul(192));
         let mut next:Option<(usize,usize,&Vec<Binding>)>=None;let mut viable=true;
         for &op in &required{
          let Some(ports)=self.bindings.get(op)else{return Err("E_INTEGRITY: original required operation graph".into());};
          for (pi,options)in ports.iter().enumerate(){
           self.charge(1,c)?;if chosen.contains_key(&(op,pi)){continue;}
           if options.is_empty(){viable=false;break;}
           if next.as_ref().is_none_or(|(_,_,old)|options.len()<old.len()){next=Some((op,pi,options));}
          }
          if !viable{break;}
         }
         if !viable{continue;}
         if let Some((op,pi,options))=next{
          for candidate in options.iter().rev(){
           self.charge(1,c)?;let mut dependency=required.clone();if let Binding::Response{operation,..}=candidate{dependency.insert(*operation);}
           let mut assignment=chosen.clone();assignment.insert((op,pi),candidate.clone());
           frontier_bytes=frontier_bytes.saturating_add((dependency.len()as u64).saturating_mul(64)+(assignment.len()as u64).saturating_mul(192));
           if frontier_bytes>self.input.memory/4{return Err("E_RESOURCE: competing original service graph frontier".into());}
           frontier.push((dependency,assignment));
          }
         }else if let Some(plan)=self.materialize(targets,&chosen,c)?{
          let key=hash(&json!(plan.0).to_string());if !seen.insert(key){continue;}
          retained=retained.saturating_add(super::engineering::resident_bytes(&json!(plan.0))?.saturating_mul(2));
          if retained>self.input.memory/4{return Err("E_RESOURCE: original service graph alternative retention".into());}
          plans.push(plan);
         }
        }
        Ok(plans)
    }
    /// Reopen the exact owner's selected graph without enumerating other
    /// candidates, and revalidate every edge against current original schema
    /// and declared port alternatives. A different graph never inherits it.
    fn reviewed_steps_for(&self,targets:&[usize],selected:&Value,c:&AtomicBool)->R<Option<(Vec<Value>,BTreeMap<usize,usize>)>>{
        let Some(rows)=selected.as_array()else{return Ok(None);};let mut order=Vec::new();let mut assignment=BTreeMap::new();
        for row in rows{
         self.charge(1,c)?;let Some((op,g))=self.ops.iter().enumerate().find(|(_,g)|row["operationId"]==g.id)else{return Ok(None);};
         if order.contains(&op)||row["method"]!="GET"||row["template"]!=g.path{return Ok(None);}
         let Some(params)=row["parameters"].as_object().filter(|v|v.len()==g.ports.len())else{return Ok(None);};
         for(pi,p)in g.ports.iter().enumerate(){
          self.charge(1,c)?;let Some(r)=params.get(&p.key)else{return Ok(None);};if r["type"]!=p.typ{return Ok(None);}
          let selected=match r["source"].as_str(){
           Some("publicInput")=>Binding::PublicInput(st(r,"key")?.to_owned()),
           Some("response")=>{let Some(previous)=r["step"].as_u64().and_then(|i|usize::try_from(i).ok()).and_then(|i|order.get(i)).copied()else{return Ok(None);};Binding::Response{operation:previous,pointer:st(r,"pointer")?.to_owned()}},
           _=>return Ok(None)
          };
          if !self.bindings[op][pi].contains(&selected){return Ok(None);}
          assignment.insert((op,pi),selected);
         }
         order.push(op);
        }
        let Some(plan)=self.materialize(targets,&assignment,c)?else{return Ok(None);};
        if json!(plan.0)!=*selected{return Ok(None);}
        Ok(Some(plan))
    }

}
fn native_field_candidates<'a>(g:&'a Get,terms:&BTreeSet<String>,matcher:&mut Option<contract_goal_role_semantics::Matcher>,c:&AtomicBool)->R<Vec<(&'a Field,usize,Option<Value>)>>{
 let mut out=Vec::new();for f in &g.fields{let hit=terms.intersection(&tokens(&format!("{} {}",f.name,f.hint))).count();if hit>0{out.push((f,hit,None));continue;}if let Some(m)=matcher{if let Some(w)=m.field(&f.name,&f.hint,c)?{out.push((f,w["actualMatchedOriginalGoalRoleCount"].as_u64().unwrap_or(1)as usize,Some(w)));}}}Ok(out)
}
fn choices(x: &Inputs, ops: &[Get], c: &AtomicBool) -> R<Vec<Value>> {
    let planner = Planner::new(x, ops, false, c)?;
    let terms = tokens(&x.objective);let mut matcher=contract_goal_role_semantics::Matcher::acquire(&x.objective,x.memory/2,planner.remaining.get()/3,c)?;
    let mut out = Vec::new();let mut retained=0u64;
    for (ix, g) in ops.iter().enumerate() {
        planner.charge(g.fields.len()as u64+1,c)?;
        let relevant=native_field_candidates(g,&terms,&mut matcher,c)?;
        if relevant.is_empty() { continue; }
        let graphs=planner.steps_for(&[ix],c)?;
        let oh = terms.intersection(&tokens(&format!("{} {}",g.id,g.hint))).count();
        for (steps,_) in graphs { for (f,hit,semantic) in &relevant {
            planner.charge(1,c)?;
            let score = ((if semantic.is_some(){6}else{10}) * *hit + 2 * oh) as i64 - steps.len() as i64;
            let mut definition = json!({"schema":"asterion.control.source-bound-public-get-definition/1",
                "steps":steps,"output":output_field(f),
                "contractSha256":x.contract_pin.clone(),"origin":x.origin,
                "externalEffectsAuthorized":false,"approvalCarriedForward":false});
            if let Some(witness)=semantic{definition["actualOriginalOutputRoleGrounding"]=witness.clone();}if let Some(server)=&x.reviewed_server{definition["reviewedServerUrl"]=json!(server);}definition["definitionDigest"] = json!(hash(&definition.to_string()));
            retained=retained.saturating_add(super::engineering::resident_bytes(&definition)?.saturating_mul(2));if retained>x.memory/4{return Err("E_RESOURCE: original service definition retention requires a greater current grant".into());}out.push((score, definition));
        }}
    }
    // A report may require separate original values without any terminal join API.
    // Admit the bundle only for uniquely named, independently supported fields
    // explicitly present in the objective; retain exact originating observations.
    let mut named = BTreeMap::<String, Vec<(usize, &Field)>>::new();
    for (ix, g) in ops.iter().enumerate() {
        planner.charge(g.fields.len()as u64+1,c)?;
        for f in &g.fields {
            if !matches!(f.typ.as_str(),"string"|"integer"|"number"|"boolean"){continue;}let ft = tokens(&f.name);
            if !ft.is_empty() && ft.is_subset(&terms) {
                named.entry(f.name.to_ascii_lowercase()).or_default().push((ix, f));
            }
        }
    }
    if named.len()>=2 && named.values().all(|v| v.len() == 1) {
        let requested: Vec<_> = named.into_values().map(|v| v[0]).collect();
        let mut targets: Vec<_> = requested.iter().map(|(ix, _)| *ix).collect();
        targets.sort_unstable();
        targets.dedup();
        if targets.len() > 1 {
            for (steps, positions) in planner.steps_for(&targets,c)? {
                let fields: Vec<_> = requested.iter().map(|(ix, f)| json!({
                    "name": f.name, "step": positions[ix], "pointer": f.path, "type": f.typ,
                })).collect();
                let mut definition = json!({
                    "schema":"asterion.control.source-bound-public-get-definition/1",
                    "steps":steps, "output":{"kind":"observed-field-bundle","fields":fields},
                    "contractSha256":x.contract_pin.clone(),"origin":x.origin,
                    "externalEffectsAuthorized":false,"approvalCarriedForward":false
                });
                if let Some(server)=&x.reviewed_server{definition["reviewedServerUrl"]=json!(server);}definition["definitionDigest"] = json!(hash(&definition.to_string()));
                retained=retained.saturating_add(super::engineering::resident_bytes(&definition)?.saturating_mul(2));if retained>x.memory/4{return Err("E_RESOURCE: original source field bundle retention".into());}out.push((20 * requested.len() as i64 - steps.len() as i64, definition));
            }
        }
    }
    if let Some(m)=&matcher{planner.charge(m.used(),c)?;}
    out.sort_by(|a,b| b.0.cmp(&a.0).then_with(|| a.1["definitionDigest"].as_str().cmp(&b.1["definitionDigest"].as_str())));
    Ok(out.into_iter().map(|p| p.1).collect())
}
/// Discover actual read graphs for a missing goal role without inventing
/// public arguments or granting a read. Symbolic plans are descriptive only;
/// the existing concrete planner must be rerun after owner supplies the exact
/// required public inputs, and every URI still has its own approval.
pub(super) fn symbolic_requirements(q:&Value,c:&AtomicBool)->R<Value>{
    let mut x=inputs(q)?;
    let ops=operations(&mut x,c)?;
    let planner=Planner::new(&x,&ops,true,c)?;
    let goal_tokens=tokens(&x.objective);let mut matcher=contract_goal_role_semantics::Matcher::acquire(&x.objective,x.memory/2,planner.remaining.get()/3,c)?;
    let mut ranked=Vec::new();let mut retained=0u64;
    for (ix,op) in ops.iter().enumerate(){
        planner.charge(op.fields.len()as u64+1,c)?;
        let relevant=native_field_candidates(op,&goal_tokens,&mut matcher,c)?;
        if relevant.is_empty(){continue;}
        let graphs=planner.steps_for(&[ix],c)?;
        for (steps,_) in graphs{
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
        for (f,hit,semantic) in &relevant{
            planner.charge(1,c)?;
            let mut view=json!({"schema":"asterion.control.symbolic-original-get-requirements/1",
                "steps":steps,"output":{"fieldName":f.name,"pointer":f.path,"type":f.typ},
                "requiredOwnerPublicInputs":missing,"sourceContractSha256":x.contract_pin.clone(),"origin":x.origin,
                "concreteReadDefinition":false,"actualNetworkReadAuthorized":false,"externalEffectsAuthorized":false});
            if let Some(witness)=semantic{view["actualOriginalOutputRoleGrounding"]=witness.clone();}if let Some(server)=&x.reviewed_server{view["reviewedServerUrl"]=json!(server);}view["requirementsDigest"]=json!(hash(&view.to_string()));
            retained=retained.saturating_add(super::engineering::resident_bytes(&view)?.saturating_mul(2));if retained>x.memory/4{return Err("E_RESOURCE: original symbolic service requirements need greater retained source memory".into());}ranked.push((*hit*if semantic.is_some(){6}else{10},steps.len()+missing.len(),view));
        }}
    }
    if let Some(m)=&matcher{planner.charge(m.used(),c)?;}
    ranked.sort_by(|a,b|b.0.cmp(&a.0).then_with(||a.1.cmp(&b.1)));
    Ok(json!({"state":"review-symbolic-original-read-requirements","choices":ranked.into_iter().map(|p|p.2).collect::<Vec<_>>(),
        "externalEffectsAuthorized":false,"actualNetworkReadAuthorized":false}))
}
/// Reopen only the exact selected original output scope after owner review.
/// Never trust a presented graph, permit a new edge, or repeat every possible
/// unrelated definition when advancing a single concrete read.
fn selected_definition(x:&Inputs,ops:&[Get],selected:&Value,c:&AtomicBool)->R<Value>{
 if selected["schema"]!="asterion.control.source-bound-public-get-definition/1"||selected["contractSha256"]!=x.contract_pin||selected["origin"]!=x.origin||selected["externalEffectsAuthorized"]!=false||selected["approvalCarriedForward"]!=false||selected["reviewedServerUrl"].as_str()!=x.reviewed_server.as_deref(){return Err("E_SCOPE: reviewed original definition identity changed".into());}
 let planner=Planner::new(x,ops,false,c)?;let terms=tokens(&x.objective);let output=&selected["output"];
 let mut semantic_witness=None;let (steps,output)=if output["kind"]=="observed-field-bundle"{
  let mut named=BTreeMap::<String,Vec<(usize,&Field)>>::new();
  for(ix,g)in ops.iter().enumerate(){planner.charge(g.fields.len()as u64+1,c)?;for f in &g.fields{if !matches!(f.typ.as_str(),"string"|"integer"|"number"|"boolean"){continue;}let ft=tokens(&f.name);if !ft.is_empty()&&ft.is_subset(&terms){named.entry(f.name.to_ascii_lowercase()).or_default().push((ix,f));}}}
  if named.len()<2||named.values().any(|rows|rows.len()!=1){return Err("E_SCOPE: original selected bundle no longer uniquely grounded".into());}
  let requested=named.into_values().map(|r|r[0]).collect::<Vec<_>>();let mut targets=requested.iter().map(|(i,_)|*i).collect::<Vec<_>>();targets.sort_unstable();targets.dedup();
  if targets.len()<2{return Err("E_SCOPE: original source bundle has no independent operation roles".into());}
  let Some((steps,positions))=planner.reviewed_steps_for(&targets,&selected["steps"],c)?else{return Err("E_SCOPE: original selected bundle dependencies no longer exact".into());};
  let fields=requested.iter().map(|(i,f)|json!({"name":f.name,"step":positions[i],"pointer":f.path,"type":f.typ})).collect::<Vec<_>>();
  (steps,json!({"kind":"observed-field-bundle","fields":fields}))
 }else{
  let retained=selected["steps"].as_array().and_then(|v|v.last()).ok_or("E_SCOPE: original selected terminal operation missing")?;
  let id=st(retained,"operationId")?;let (ix,g)=ops.iter().enumerate().find(|(_,g)|g.id==id).ok_or("E_SCOPE: original selected terminal operation changed")?;
  planner.charge(g.fields.len()as u64+1,c)?;
  let candidates=g.fields.iter().filter(|f|output["pointer"]==f.path&&output["type"]==f.typ).collect::<Vec<_>>();
  let [field]=candidates.as_slice()else{return Err("E_SCOPE: original selected output no longer uniquely grounded".into());};if terms.is_disjoint(&tokens(&format!("{} {}",field.name,field.hint))){
   let mut matcher=contract_goal_role_semantics::Matcher::acquire(&x.objective,x.memory/2,planner.remaining.get()/3,c)?.ok_or("E_SCOPE: original selected output lexical proof no longer available")?;
   semantic_witness=matcher.field(&field.name,&field.hint,c)?;planner.charge(matcher.used(),c)?;if semantic_witness.is_none(){return Err("E_SCOPE: original selected output lexical concept proof changed".into());}
  }
  let Some((steps,_))=planner.reviewed_steps_for(&[ix],&selected["steps"],c)?else{return Err("E_SCOPE: original selected dependencies no longer exact".into());};
  (steps,output_field(field))
 };
 let mut definition=json!({"schema":"asterion.control.source-bound-public-get-definition/1","steps":steps,"output":output,"contractSha256":x.contract_pin,"origin":x.origin,"externalEffectsAuthorized":false,"approvalCarriedForward":false});
 if let Some(witness)=semantic_witness{definition["actualOriginalOutputRoleGrounding"]=witness;}if let Some(server)=&x.reviewed_server{definition["reviewedServerUrl"]=json!(server);}definition["definitionDigest"]=json!(hash(&definition.to_string()));
 if &definition!=selected{return Err("E_SCOPE: no current reviewed exact source-derived definition".into());}Ok(definition)
}
fn enc(v:&Value)->R<String>{let s=match v{Value::String(s)=>s.clone(),Value::Number(n)=>n.to_string(),Value::Bool(b)=>b.to_string(),_=>return Err("E_TYPE: public argument".into())};if s=="."||s==".."||s.contains(['\\','/'])||s.contains('%'){return Err("E_SCOPE: unambiguous single public argument required".into())}let mut x=String::new();for b in s.bytes(){if b.is_ascii_alphanumeric()||b"-._~".contains(&b){x.push(b as char)}else{x.push_str(&format!("%{b:02X}"))}}Ok(x)}
fn concrete(x:&Inputs,g:&Get,step:&Value,previous:&[Value],work:&mut u64,c:&AtomicBool)->R<Value>{let mut path=g.path.clone();let mut query=Vec::new();let mut exact=BTreeMap::new();for p in &g.ports{let b=&step["parameters"][&p.key];let v=if b["source"]=="publicInput"{x.data.get(&p.key)}else{b["step"].as_u64().and_then(|i|previous.get(i as usize)).and_then(|o|b["pointer"].as_str().and_then(|ptr|o.pointer(ptr)))}.filter(|v|scalar(v,&p.typ)).ok_or("E_EVIDENCE: selected response did not supply the typed next argument")?;match super::contract_schema::matches_declared_value(&x.d,&p.original_schema,v,work,c)?{Some(true)=>{},Some(false)=>return Err("E_EVIDENCE: actual next argument violates original declared parameter constraints".into()),None=>return Err("E_EVIDENCE: original declared next-argument compatibility unresolved".into())};let u=enc(v)?;if p.loc=="path"{path=path.replace(&format!("{{{}}}",p.key),&u)}else{query.push(format!("{}={}",p.key,u))}exact.insert(&p.key,v);}let mut url=format!("{}{path}",x.base);if !query.is_empty(){url.push('?');url.push_str(&query.join("&"));}if url.len()>2048{return Err("E_RESOURCE: concrete GET too long".into())}Ok(json!({"method":"GET","url":url,"same_origin":x.origin,"request_digest":hash(&format!("GET\n{}\n{}",x.origin,url)),"disclosedArguments":exact,"operationId":g.id,"requiresSeparateOwnerApproval":true,"robotsPolicyReadAtSameOrigin":true,"credentialsSent":false,"redirectsFollowed":false,"externalEffectsAuthorized":false}))}
fn original(w:&Value,read:&Value)->R<Value>{let r=w.get("observation").unwrap_or(w);let raw=st(r,"payloadJson")?;if raw.len()>155000||r["schema"]!="asterion.control.integration-observation/1"||r["capability"]!="contract.public_json_read"||r["access"]!="public-source-read"||r["externalEffectsAuthorized"]!=false||r["generalTruthEstablished"]!=false||r["observedOnly"]!=true||r["payloadSha256"]!=hash(raw){return Err("E_SCOPE: actual reviewed worker original required".into())}let p:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: worker original envelope")?;let doc=st(&p,"responseText")?;if p!=r["payload"]||p["schema"]!="asterion.control.reviewed-get-original/1"||p["method"]!="GET"||p["url"]!=read["url"]||p["origin"]!=read["same_origin"]||p["requestSha256"]!=read["request_digest"]||p["credentialsSent"]!=false||p["redirectsFollowed"]!=false||p["externalEffectsAuthorized"]!=false||p["furtherReadsAuthorized"]!=false||p["observedOnly"]!=true||doc.len()>65536||hash(doc)!=st(&p,"responseSha256")?{return Err("E_INTEGRITY: original HTTP facts or review changed".into())}let obj:Value=serde_json::from_str(doc).map_err(|_|"E_TYPE: admitted original JSON")?;Ok(obj)}
pub(crate) fn step(q:&Value,c:&AtomicBool)->R<Value>{let mut x=inputs(q)?;let ops=operations(&mut x,c)?;if q["selectedDefinition"].is_null(){let candidates=choices(&x,&ops,c)?;return Ok(json!({"state":"review-source-derived-read-definitions","scopeDigest":x.scope,"choices":candidates,"constructionBasis":"declared response link or unique named component; original public inputs","originalServiceContacted":false,"readAuthorized":false,"externalEffectsAuthorized":false}))}let definition=selected_definition(&x,&ops,&q["selectedDefinition"],c)?;let steps=definition["steps"].as_array().ok_or("E_TYPE: route")?;let history=q["observations"].as_array().ok_or("E_TYPE: prior separately approved observations")?;if history.len()>steps.len(){return Err("E_SCOPE: unexpected extra read".into())};let mut prev=Vec::new();let mut receipt_pins=Vec::new();let mut schema_work=x.work;for(i,s)in steps.iter().enumerate(){let g=ops.iter().find(|g|s["operationId"]==g.id).ok_or("E_SCOPE: definition source changed")?;let exact=concrete(&x,g,s,&prev,&mut schema_work,c)?;if let Some(w)=history.get(i){if w["approvedConcreteRead"]!=exact{return Err("E_SCOPE: previous concrete GET review changed".into())}let value=original(w,&exact)?;match super::contract_schema::matches_declared_value(&x.d,&g.original_response_schema,&value,&mut schema_work,c)?{Some(true)=>{},Some(false)=>return Err("E_EVIDENCE: actual original HTTP response contradicts its declared schema".into()),None=>return Err("E_EVIDENCE: actual original HTTP response schema meaning remains unresolved".into())};prev.push(value);receipt_pins.push(w["observation"]["payloadSha256"].clone())}else{return Ok(json!({"state":"review-one-concrete-public-get","scopeDigest":x.scope,"sourceBoundReadDefinition":definition,"stepIndex":i,"priorObservationDigests":receipt_pins,"nextRead":exact,"newNetworkReadExecuted":false,"externalEffectsAuthorized":false}))}}
 let out = &definition["output"];
 let (val, evidence) = if out["kind"] == "observed-field-bundle" {
     let mut values = BTreeMap::new();
     let mut evidence = BTreeMap::new();
     for f in out["fields"].as_array().ok_or("E_INTEGRITY: expected selected output fields")? {
         let ix = f["step"].as_u64().ok_or("E_INTEGRITY: output source step")? as usize;
         let pointer = st(f,"pointer")?;
         let name = st(f,"name")?;
         let v = prev.get(ix).and_then(|p|p.pointer(pointer)).filter(|y|observed_type(y,f["type"].as_str().unwrap_or("")))
             .ok_or("E_EVIDENCE: required original typed output not observed")?;
         values.insert(name, v);
         evidence.insert(name, json!({"step":ix,"pointer":pointer,"sourceReceiptDigest":receipt_pins[ix]}));
     }
     (json!(values), json!(evidence))
 } else {
     let val=prev.last().and_then(|p|p.pointer(out["pointer"].as_str()?)).filter(|y|observed_type(y,out["type"].as_str().unwrap_or("")))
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
