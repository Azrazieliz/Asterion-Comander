//! Compose genuinely new source-defined mechanisms from independently
//! acquired current source carriers for a persistently failing owned-source
//! objective. No held oracle labels, new qualification, activation or build.
//! The existing native source compiler emits an isolated private Rust module;
//! an exact original pure callable is the typed migration boundary.
use super::super::{analysis,digest,mechanism_linker,mechanism_rust,rust_linker,source_projection};
use crate::cognition::native_skill;
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use serde::{Deserialize,Serialize};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn hex(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source operator composition".into())}else{Ok(())}}
fn canon(s:&str)->String{s.chars().filter(|x|x.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn string(s:&str)->String{format!("{s:?}")}
fn allowed(path:&str)->bool{
 path.starts_with("native/control-")&&path.contains("/src/")&&path.ends_with(".rs")&&!path.split('/').any(|p|matches!(p,""|"."|".."|"test"|"tests"))&&
 !["independent_","approval","authorization","activation","self_source","self_upgrade","source_successor","credential","security"].iter().any(|a|path.contains(a))
}
pub(super) fn sensitive(s:&str)->bool{let s=s.to_ascii_lowercase();["authoriz","permission","ownerreview","owner_review","allowlist","denylist","activation","privilege","authentication","credential","secret","securityexception","e_scope","e_provenance"].iter().any(|a|s.contains(a))}
fn pins(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter(|r|hex(r)).filter_map(Value::as_str).map(str::to_owned).collect()}
fn witness_pins(v:&Value,out:&mut BTreeSet<String>){match v{Value::Object(o)=>for(k,v)in o{if (k.ends_with("Sha256")||k.ends_with("Digest")||k.ends_with("ContentPin"))&&hex(v){out.insert(v.as_str().unwrap().into());}else if v.is_array()||v.is_object(){witness_pins(v,out);}},Value::Array(a)=>for x in a{witness_pins(x,out)},_=>{}}}
fn source_shape(s:&Value)->Value{match s["kind"].as_str(){
 Some("record")=>json!({"kind":"record","fields":s["fields"].as_object().into_iter().flatten().map(|(k,v)|(k.clone(),source_shape(v))).collect::<BTreeMap<_,_>>()}),
 Some("array")=>json!({"kind":"array","item":source_shape(&s["items"])}),Some("union")=>json!({"kind":"union","variants":s["options"].as_array().into_iter().flatten().map(source_shape).collect::<Vec<_>>()}),
 Some("unsignedInteger")=>json!({"kind":"number"}),Some(k)=>json!({"kind":k}),None=>Value::Null}}
#[derive(Clone)]
struct Donor{artifact:String,name:String,stage:Value,contract:BTreeMap<String,Value>,outputs:BTreeMap<String,Value>,content:BTreeSet<String>,lease:Value}
fn inventory(q:&Value,protected:&BTreeSet<String>,c:&AtomicBool)->R<Vec<Donor>>{
 let catalog=&q["liveProjectCompetenceCatalog"];if catalog["project"]!="Control"||catalog["externalEffectsAuthorized"]!=false{return Ok(vec![]);}
 let mut out=Vec::new();for(name,cap)in catalog["capsules"].as_object().into_iter().flatten(){
  stop(c)?;native_skill::validate_capsule(cap)?;let Some([stage])=cap["body"]["stages"].as_array().map(Vec::as_slice)else{continue;};
  let proof=&stage["actualIndependentObservedInterfaceExpansion"]["body"];
  if proof["schema"]!="asterion.control.independently-observed-goal-skill-interface/1"||proof["actualFrozenWrappedProgramDigest"]!=stage["programDigest"]||proof["heldLabelsUsedToConstructProgram"]!=false||proof["externalEffectsAuthorized"]!=false{continue;}
  let Some(lease)=catalog["capsulePins"].as_array().into_iter().flatten().find(|r|r["artifactDigest"]==cap["digest"]&&hex(&r["originResultPin"])&&hex(&r["recordPin"]))else{continue;};
  let Some(contract)=stage["inputShape"]["fields"].as_object()else{continue;};let Some(outputs)=stage["outputShape"]["fields"].as_object()else{continue;};if contract.is_empty()||outputs.is_empty(){continue;}
  // Exact live independent source support, not a standalone inferred
  // equivalence. Counterexamples in the protected target lineage cannot
  // become a donor's training or qualification evidence.
  let mut content=pins(&cap["body"]["originalSourceContentPins"]);let mut independent=BTreeSet::new();
  for src in stage["originalEvidenceSources"].as_array().into_iter().flatten(){let mut one=pins(&src["originalIndependentWitnessSha256s"]);if hex(&src["sourceSha256"]){one.insert(src["sourceSha256"].as_str().unwrap().into());}content.extend(one.iter().cloned());if src["supportKind"]=="independent-assessment"{independent.extend(one);}}
  if independent.is_empty()||content.is_empty()||!content.is_disjoint(protected){continue;}
  out.push(Donor{artifact:cap["digest"].as_str().unwrap().into(),name:name.clone(),stage:stage.clone(),contract:contract.iter().map(|(k,v)|(k.clone(),v.clone())).collect(),outputs:outputs.iter().map(|(k,v)|(k.clone(),v.clone())).collect(),content,lease:lease.clone()});
 }out.sort_by_key(|r|r.artifact.clone());Ok(out)
}
#[derive(Clone)]
struct Slot{role:String,shape:Value,expr:Value,origin:BTreeSet<String>,stage:Option<usize>,ancestors:BTreeSet<usize>,identity:String}
#[derive(Clone)]
struct Plan{slots:Vec<Slot>,used:BTreeSet<String>,content:BTreeSet<String>,functions:BTreeMap<String,Value>,bindings:Vec<Value>,links:Vec<Value>,used_inputs:BTreeSet<String>,input_guards:BTreeMap<String,Value>}
fn ancestry(q:&Value)->R<Option<(Value,BTreeSet<String>,BTreeSet<String>,BTreeSet<String>)>>{
 let h=&q["actualOwnedSourceConstructionHistory"];let source=&h["actualOriginalFailureComponentScope"];
 if h["actualPersistentComparableFailureObserved"]!=true||h["allLinkedActualRecordsRevalidated"]!=true||source["actualOriginalFailureBasisWorkLeaseRevalidated"]!=true||source["externalEffectsAuthorized"]!=false||!hex(&source["actualOriginalFailureBasisPin"])||!hex(&source["actualOriginalCandidateResultPin"]){return Ok(None);}
 let Some(rows)=h["latestToEarliest"].as_array().filter(|a|a.len()>=2)else{return Ok(None);};
 let mut failure_counts=BTreeMap::<String,usize>::new();let mut passing=BTreeSet::new();let mut protected=BTreeSet::new();
 for (i,row)in rows.iter().enumerate(){for case in row["cases"].as_array().into_iter().flatten(){
  if !case["originalInputWitness"].is_object()||!case["independentOriginalOracleWitness"].is_object(){return Err("E_INTEGRITY: original independent source failure witness changed".into());}
  witness_pins(&case["originalInputWitness"],&mut protected);witness_pins(&case["independentOriginalOracleWitness"],&mut protected);
  let id=sha(&json!([case["caseId"],case["domain"],case["originalInputWitness"],case["independentOriginalOracleWitness"]]).to_string());
  if case["candidateMatchedOriginalOracle"]==false{if i==0{failure_counts.insert(id,1);}else if let Some(n)=failure_counts.get_mut(&id){*n+=1;}}
  else if case["candidateMatchedOriginalOracle"]==true&&i==0{passing.insert(id);}
 }}
 let persistent=failure_counts.into_iter().filter(|(_,n)|*n>=2).map(|(p,_)|p).collect::<BTreeSet<_>>();
 if persistent.is_empty()||protected.is_empty(){return Ok(None);}Ok(Some((source.clone(),persistent,passing,protected)))
}
fn role_matches(role:&str,objective:&str,symbol:&str)->bool{
 let words=super::super::repository_autodiscovery::words(role);if words.is_empty(){return false;}let goal=super::super::repository_autodiscovery::words(objective);let entry=super::super::repository_autodiscovery::words(symbol);
 words.is_subset(&goal)&&!words.is_disjoint(&entry)
}
// A compact depth-first continuation stores choices, not duplicated programs
// and source examples. Every step's typed assignment and link is reconstructed
// from the exact retained live catalog on renewal. Independent branches may
// later join; an admitted terminal must depend on every proposed operation.
#[derive(Clone,Serialize,Deserialize,Default)]
struct Frame{donor:usize,assignment:Vec<usize>,inspected_terminal:bool}
#[derive(Clone,Serialize,Deserialize)]
struct Choice{donor:usize,slots:Vec<usize>}
#[derive(Clone,Serialize,Deserialize)]
struct Alternative{choices:Vec<Choice>,terminal:usize,identity:String,prior_pass:BTreeSet<String>,prior_witnesses:BTreeSet<String>}
#[derive(Clone,Serialize,Deserialize)]
struct Tier{prior_pass:BTreeSet<String>,representatives:Vec<Alternative>}
#[derive(Clone,Serialize,Deserialize)]
struct Search{path:Vec<Choice>,stack:Vec<Frame>,tiers:Vec<Tier>,visited:u64}
impl Default for Search{fn default()->Self{Self{path:vec![],stack:vec![Frame::default()],tiers:vec![],visited:0}}}
enum Selection{Pending(Search),PendingMemory(Search,u64),Complete(Vec<Alternative>,u64)}
fn initial_plan(initial:&BTreeMap<String,Value>)->Plan{Plan{slots:initial.iter().map(|(role,shape)|Slot{role:role.clone(),shape:shape.clone(),expr:json!({"op":"input","path":format!("/{}",esc(role))}),origin:BTreeSet::from([role.clone()]),stage:None,ancestors:BTreeSet::new(),identity:sha(&json!(["original-input",role,shape]).to_string())}).collect(),used:BTreeSet::new(),content:BTreeSet::new(),functions:BTreeMap::new(),bindings:vec![],links:vec![],used_inputs:BTreeSet::new(),input_guards:BTreeMap::new()}}
fn role_choices(p:&Plan,role:&str,required:&Value)->Vec<usize>{
 let compatible=|slot:&Slot|native_skill::compatible(&slot.shape,required)||slot.stage.is_none()&&slot.shape["kind"]=="any"&&required["optional"]!=true;
 let exact=p.slots.iter().enumerate().filter(|(_,slot)|canon(&slot.role)==canon(role)&&compatible(slot)).map(|(i,_)|i).collect::<Vec<_>>();if !exact.is_empty(){return exact;}
 // A source-acquired typed callable can be used after original variable
 // names change. Exact type/provenance compatibility supplies candidate
 // bindings, never fabricated semantic equality. Multiple compatible
 // roles remain independently competing assignments in the same search.
 if required["kind"]=="any"||required["optional"]==true||required["nullable"]==true{return vec![];}
 p.slots.iter().enumerate().filter(|(_,slot)|slot.shape["kind"]!="any"&&slot.shape["optional"]!=true&&slot.shape["nullable"]!=true&&native_skill::compatible(&slot.shape,required)).map(|(i,_)|i).collect()
}
fn assignments(p:&Plan,d:&Donor)->Vec<Vec<usize>>{d.contract.iter().map(|(role,required)|role_choices(p,role,required)).collect()}
fn extend(p:&Plan,d:&Donor,selected:&[usize])->R<Option<Plan>>{
 if p.used.contains(&d.artifact)||!p.content.is_disjoint(&d.content)||selected.len()!=d.contract.len(){return Ok(None);}
 let mut args=BTreeMap::new();let mut original=BTreeSet::new();let mut ancestors=BTreeSet::new();let mut links=Vec::new();let mut guards=p.input_guards.clone();let mut identities=BTreeMap::new();
 for ((role,required),at) in d.contract.iter().zip(selected){let Some(slot)=p.slots.get(*at)else{return Ok(None);};
  if !role_choices(p,role,required).contains(at){return Ok(None);}
  if slot.stage.is_none()&&slot.shape["kind"]=="any"{if guards.get(&slot.role).is_some_and(|prior|prior!=required){return Ok(None);}guards.insert(slot.role.clone(),required.clone());}
  args.insert(role.clone(),slot.expr.clone());original.extend(slot.origin.iter().cloned());ancestors.extend(slot.ancestors.iter().copied());identities.insert(role.clone(),slot.identity.clone());
  links.push(json!({"actualConsumerInputRole":role,"actualProducerRole":slot.role,"actualProducerStage":slot.stage,"actualConsumerRequiredShape":required,"actualProducerObservedShape":slot.shape,"actualProducerIdentity":slot.identity,"actualExactNameCorrespondence":canon(&slot.role)==canon(role),"actualStructuralRenamedRoleBindingHypothesis":canon(&slot.role)!=canon(role),"actualIndependentRoleSemanticEquivalenceStillRequired":canon(&slot.role)!=canon(role)}));
 }
 let index=p.bindings.len();ancestors.insert(index);let alias=format!("native_evolved_role_{index}");
 let(ns,entry)=mechanism_linker::link(&d.stage["program"],&format!("self-source-operator:{index}:{}",d.artifact))?;
 let mut current=p.clone();current.input_guards=guards;current.used.insert(d.artifact.clone());current.content.extend(d.content.iter().cloned());current.functions.extend(ns);
 current.bindings.push(json!({"name":alias,"value":{"op":"call","name":entry,"args":[{"op":"record","fields":args}]}}));
 current.links.push(json!({"actualNewStage":index,"actualRetainedQualifiedArtifact":d.artifact,"actualSourceCarrierProgramDigest":d.stage["programDigest"],"actualExactOwnerRetainedLease":d.lease,"actualNamedTypedConnections":links}));
 current.used_inputs.extend(original.iter().cloned());
 for(role,shape)in &d.outputs{if shape["optional"]==true||shape["nullable"]==true{continue;}
  let identity=sha(&json!(["source-operation",d.stage["programDigest"],d.artifact,identities,role,shape]).to_string());
  current.slots.push(Slot{role:role.clone(),shape:shape.clone(),expr:json!({"op":"get","value":{"op":"var","name":alias},"path":format!("/{}",esc(role))}),origin:original.clone(),stage:Some(index),ancestors:ancestors.clone(),identity});
 }Ok(Some(current))
}
fn rebuild(initial:&BTreeMap<String,Value>,donors:&[Donor],choices:&[Choice],c:&AtomicBool)->R<Plan>{let mut p=initial_plan(initial);for choice in choices{stop(c)?;p=extend(&p,donors.get(choice.donor).ok_or("E_INTEGRITY: retained source carrier continuation")?,&choice.slots)?.ok_or("E_INTEGRITY: retained source role composition continuation")?;}Ok(p)}
fn signature_pin(s:&Value)->String{sha(&json!([s["parameters"],s["inputProjection"],s["returnProjection"]]).to_string())}
fn case_id(case:&Value)->String{sha(&json!([case["caseId"],case["domain"],case["originalInputWitness"],case["independentOriginalOracleWitness"]]).to_string())}
// Exact historical objective outcomes are evidence about the same graph and
// callable only. Donor success counts never imply the whole replacement works.
fn prior_proof(q:&Value,path:&str,symbol:&str,identity:&str,signature:&Value,persistent:&BTreeSet<String>,controls:&BTreeSet<String>)->Option<(BTreeSet<String>,BTreeSet<String>)>{
 let mut pass=BTreeSet::new();let mut fail=BTreeSet::new();let mut witnesses=BTreeSet::new();
 for row in q["actualOwnedSourceConstructionHistory"]["latestToEarliest"].as_array().into_iter().flatten(){let m=&row["actualSourceMechanismMigrationIdentity"];
  if m["actualCanonicalComposedGraphIdentity"]!=identity||m["actualOriginalSourceCallable"]!=symbol||m["actualOriginalSourceFile"]!=path||m["actualOriginalTypedCallableSignatureDigest"]!=signature_pin(signature){continue;}
  for case in row["cases"].as_array().into_iter().flatten(){let id=case_id(case);if !persistent.contains(&id)&&!controls.contains(&id){continue;}match case["candidateMatchedOriginalOracle"].as_bool(){Some(true)=>{pass.insert(id);},Some(false)=>{fail.insert(id);},None=>{}}}
  if hex(&row["workerReceiptSha256"]){witnesses.insert(row["workerReceiptSha256"].as_str().unwrap().into());}
 }
 // Contradictory behavior or a regression on any original objective is not
 // hidden by aggregate success. Search another current source mechanism.
 if !fail.is_empty(){return None;}Some((pass,witnesses))
}
fn offer(tiers:&mut Vec<Tier>,a:Alternative){
 if tiers.iter().any(|t|t.prior_pass!=a.prior_pass&&a.prior_pass.is_subset(&t.prior_pass)){return;}
 tiers.retain(|t|t.prior_pass==a.prior_pass||!t.prior_pass.is_subset(&a.prior_pass));
 if let Some(t)=tiers.iter_mut().find(|t|t.prior_pass==a.prior_pass){
  // Retain every distinct nondominated graph identity and its exact
  // localized typed role binding. The physical search-state grant governs
  // renewal; two representatives do not constitute a complete portfolio.
  if !t.representatives.iter().any(|v|v.identity==a.identity){t.representatives.push(a);}return;
 }tiers.push(Tier{prior_pass:a.prior_pass.clone(),representatives:vec![a]});
}
fn choose_graph(initial:&BTreeMap<String,Value>,expected:&Value,objective:&str,path:&str,symbol:&str,signature:&Value,donors:&[Donor],q:&Value,persistent:&BTreeSet<String>,controls:&BTreeSet<String>,mut search:Search,work:&mut u64,c:&AtomicBool)->R<Selection>{
 let max_memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20)/5;
 let mut cached=None::<Plan>;
 if search.stack.len()!=search.path.len()+1{return Err("E_INTEGRITY: native source graph continuation depth".into());}
 while !search.stack.is_empty(){
  stop(c)?;if *work==0{return Ok(Selection::Pending(search));}
  if cached.is_none(){cached=Some(rebuild(initial,donors,&search.path,c)?);}
  let plan=cached.as_ref().unwrap();
  let cost=super::super::resident_bytes(&json!([plan.bindings,plan.functions,plan.links,search]))?.saturating_mul(2);
  if cost>max_memory{return Ok(Selection::PendingMemory(search,cost.saturating_mul(5)));}
  let at=search.stack.len()-1;
  if !search.stack[at].inspected_terminal{
   search.stack[at].inspected_terminal=true;*work-=1;search.visited=search.visited.saturating_add(1);
   for(index,slot)in plan.slots.iter().enumerate(){
    if slot.stage!=plan.bindings.len().checked_sub(1)||slot.stage.is_none()||slot.ancestors.len()!=plan.bindings.len()||slot.origin.len()!=initial.len()||!initial.keys().all(|k|slot.origin.contains(k))||!(expected["kind"]=="any"&&role_matches(&slot.role,objective,symbol)||expected["kind"]!="any"&&native_skill::compatible(&slot.shape,expected)){continue;}
    let identity=sha(&json!(["typed-source-terminal",slot.identity,expected,plan.input_guards]).to_string());
    if let Some((prior_pass,prior_witnesses))=prior_proof(q,path,symbol,&identity,signature,persistent,controls){offer(&mut search.tiers,Alternative{choices:search.path.clone(),terminal:index,identity,prior_pass,prior_witnesses});}
   }
   continue;
  }
  let d=search.stack[at].donor;
  if d>=donors.len(){search.stack.pop();search.path.pop();cached=None;continue;}
  *work-=1;let donor=&donors[d];
  if plan.used.contains(&donor.artifact)||!plan.content.is_disjoint(&donor.content){search.stack[at].donor+=1;search.stack[at].assignment.clear();continue;}
  let options=assignments(plan,donor);
  if options.iter().any(Vec::is_empty){search.stack[at].donor+=1;search.stack[at].assignment.clear();continue;}
  if search.stack[at].assignment.is_empty(){search.stack[at].assignment=vec![0;options.len()];}
  let candidate_cost=super::super::resident_bytes(&donor.stage["program"])?.saturating_mul(4);if candidate_cost>max_memory.saturating_sub(cost){return Ok(Selection::PendingMemory(search,cost.saturating_add(candidate_cost).saturating_mul(5)));}
  let digits=&mut search.stack[at].assignment;
  if digits.len()!=options.len()||digits.iter().zip(&options).any(|(i,a)|*i>=a.len()){return Err("E_INTEGRITY: typed source mapping cursor changed".into());}
  let selected=digits.iter().zip(&options).map(|(i,a)|a[*i]).collect::<Vec<_>>();
  let mut carry=true;for(i,possible)in digits.iter_mut().zip(&options).rev(){*i+=1;if *i<possible.len(){carry=false;break;}*i=0;}
  if carry{search.stack[at].donor+=1;search.stack[at].assignment.clear();}
  if let Some(next)=extend(plan,donor,&selected)?{search.path.push(Choice{donor:d,slots:selected});search.stack.push(Frame::default());cached=Some(next);}
 }
 let alternatives=search.tiers.into_iter().flat_map(|t|t.representatives).collect();
 Ok(Selection::Complete(alternatives,search.visited))
}
pub(super) fn typed_input_expr(ty:&str,name:&str,module:&str)->Option<String>{Some(match ty{
 "Bool"=>format!("{module}::V::Bool({name})"),"I64"=>format!("{module}::V::Int({name})"),"I32"=>format!("{module}::V::Int(i64::from({name}))"),
 "U64"=>format!("match i64::try_from({name}) {{ Ok(v)=>{module}::V::Int(v),Err(_)=>{module}::V::UInt({name}) }}"),"U32"=>format!("{module}::V::Int(i64::from({name}))"),
 "Usize"=>format!("match i64::try_from({name}) {{ Ok(v)=>{module}::V::Int(v),Err(_)=>{module}::V::UInt({name} as u64) }}"),"String"|"Str"=>format!("{module}::V::Text({name}.to_owned())"),"Value"=>format!("{module}::from_json(&{name})?"),"BorrowedValue"=>format!("{module}::from_json({name})?"),_=>return None})}
pub(super) fn target_result(projection:&str,module:&str)->Option<String>{Some(match projection{
 "boolean"=>format!("if let Ok({module}::V::Bool(v))=candidate {{ return v; }}"),
 "integer-i64"=>format!("if let Ok({module}::V::Int(v))=candidate {{ return v; }}"),
 "integer-i32"=>format!("if let Ok({module}::V::Int(v))=candidate {{ if let Ok(v)=i32::try_from(v) {{ return v; }} }}"),
 "integer-u64"=>format!("match candidate {{ Ok({module}::V::UInt(v))=>return v,Ok({module}::V::Int(v))=>if let Ok(v)=u64::try_from(v){{return v;}},_=>{{}} }}"),
 "integer-u32"|"integer-usize"=>{let t=if projection=="integer-u32"{"u32"}else{"usize"};format!("match candidate {{ Ok({module}::V::UInt(v))=>if let Ok(v)={t}::try_from(v){{return v;}},Ok({module}::V::Int(v))=>if let Ok(v)={t}::try_from(v){{return v;}},_=>{{}} }}")},
 "owned-string"=>format!("if let Ok({module}::V::Text(v))=candidate {{ return v; }}"),
 "json"=>format!("if let Ok(v)=candidate {{ if let Some(v)={module}::to_json(v){{ return v; }} }}"),_=>return None})}
// Source-generated role checks are part of the typed input adapter only;
// no labels or result acceptance predicates enter construction.
fn guard(shape:&Value,v:&str)->Option<String>{
 let nullable=shape["nullable"]==true;let g=match shape["kind"].as_str()?{
 "integer"=>format!("matches!({v},V::Int(_))"),"number"=>format!("matches!({v},V::Int(_)|V::UInt(_)|V::Float(_))"),"boolean"=>format!("matches!({v},V::Bool(_))"),"string"=>format!("matches!({v},V::Text(_))"),"null"=>format!("matches!({v},V::Null)"),
 "record"=>{let mut fields=Vec::new();for(k,s)in shape["fields"].as_object()?{let test=guard(s,"nested")?;let k=string(k);fields.push(if s["optional"]==true{format!("fields.get({k}).map_or(true,|nested|{test})")}else{format!("fields.get({k}).is_some_and(|nested|{test})")});}format!("match {v}{{V::Record(fields)=>{},_=>false}}",if fields.is_empty(){"true".into()}else{fields.join("&&")})},
 "array"=>format!("match {v}{{V::List(items)=>items.iter().all(|nested|{}),_=>false}}",guard(&shape["item"],"nested")?),
 "union"=>shape["variants"].as_array()?.iter().map(|s|guard(s,v)).collect::<Option<Vec<_>>>()?.join("||"),_=>return None};
 Some(if nullable{format!("(matches!({v},V::Null)||({g}))")}else{format!("({g})")})
}
pub(super) const JSON_BRIDGE:&str=r#"
pub(super) fn from_json(v:&serde_json::Value)->Result<V,String>{Ok(match v{
serde_json::Value::Null=>V::Null,serde_json::Value::Bool(x)=>V::Bool(*x),serde_json::Value::Number(n)=>if let Some(x)=n.as_i64(){V::Int(x)}else if let Some(x)=n.as_u64(){V::UInt(x)}else{let x=n.as_f64().filter(|x|x.is_finite()).ok_or("original JSON number outside native exact input")?;V::Float(if x==0.0{0}else{x.to_bits()})},
serde_json::Value::String(x)=>V::Text(x.clone()),serde_json::Value::Array(a)=>V::List(a.iter().map(from_json).collect::<Result<Vec<_>,String>>()?),serde_json::Value::Object(o)=>V::Record(o.iter().map(|(k,v)|Ok((k.clone(),from_json(v)?))).collect::<Result<BTreeMap<_,_>,String>>()?)})}
pub(super) fn to_json(v:V)->Option<serde_json::Value>{Some(match v{
V::Null=>serde_json::Value::Null,V::Bool(v)=>serde_json::Value::Bool(v),V::Int(v)=>serde_json::json!(v),V::UInt(v)=>serde_json::json!(v),V::Float(v)=>serde_json::Value::Number(serde_json::Number::from_f64(f64::from_bits(v))?),V::Text(v)=>serde_json::Value::String(v),
V::List(v)=>serde_json::Value::Array(v.into_iter().map(to_json).collect::<Option<Vec<_>>>()?),V::Record(v)=>serde_json::Value::Object(v.into_iter().map(|(k,v)|Some((k,to_json(v)?))).collect::<Option<serde_json::Map<String,serde_json::Value>>>()?)})}
"#;
struct Target<'a>{path:&'a str,symbol:&'a str,file:&'a Value,source:&'a str,linked:Value,signature:Value,input:BTreeMap<String,Value>,output:Value}
fn target<'a>(q:&'a Value,witness:&'a Value,memory:u64,c:&AtomicBool)->R<Option<Target<'a>>>{
 let snapshot=&q["snapshot"];let files=snapshot["files"].as_array().ok_or("E_SCOPE: exact currently authorized source tree")?;
  stop(c)?;if witness["actualRuntimeDefectEstablished"]!=false||!hex(&witness["originalFileSha256"]){return Ok(None);}
  let Some(path)=witness["originalFilePath"].as_str().filter(|p|allowed(p))else{return Ok(None);};let Some(symbol)=witness["originalSymbol"].as_str().and_then(|s|s.rsplit("::").next())else{return Ok(None);};
  if syn::parse_str::<syn::Ident>(symbol).is_err(){return Ok(None);}
  let Some(file)=files.iter().find(|f|f["path"]==path)else{return Ok(None);};let source=file["source"].as_str().ok_or("E_SCOPE: exact original source callable")?;if sha(source)!=file["sha256"]{return Err("E_INTEGRITY: current owned source bytes changed".into());}
  let history=&q["actualOwnedSourceConstructionHistory"]["latestToEarliest"][0]["actualCandidateChangedSourcePins"];
  if file["sha256"]!=witness["originalFileSha256"]&&!(history[path]["beforeSha256"]==witness["originalFileSha256"]&&history[path]["afterSha256"]==file["sha256"]){return Ok(None);}
  let linked=match rust_linker::import(snapshot,path,symbol,memory/3,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>return Ok(None)};
  let binding=&linked["binding"];let Some(body)=binding["originalBody"].as_str().filter(|b|!sensitive(b))else{return Ok(None);};
  let Some(projection)=binding["returnProjection"].as_str()else{return Ok(None);};
  let parsed=match syn::parse_file(source){Ok(v)=>v,Err(_)=>return Ok(None)};let profiles=source_projection::rust_declaration_profiles(&parsed,c)?;let Some(signature)=profiles.get(symbol).cloned()else{return Ok(None);};
  let Some(parameters)=signature["parameters"].as_object()else{return Ok(None);};if parameters.is_empty(){return Ok(None);}
  let Some(input)=signature["inputProjection"]["shape"]["fields"].as_object()else{return Ok(None);};let input=input.iter().map(|(k,v)|(k.clone(),source_shape(v))).collect::<BTreeMap<_,_>>();let output=source_shape(&signature["returnProjection"]["shape"]);
 Ok(Some(Target{path,symbol,file,source,linked,signature,input,output}))
}
const CURSOR:&str="asterion.control.self-source-operator-search-cursor/1";
#[derive(Clone,Serialize,Deserialize)]
struct SelectedTarget{witness:usize,location:String,alternative:Alternative,evidence:Value}
#[derive(Clone,Serialize,Deserialize,Default)]
struct Across{witness:usize,search:Search,selected:Vec<SelectedTarget>,visited:u64}
fn suspension(scope:&str,across:&Across)->R<Value>{let body=json!({"schema":CURSOR,"exactSearchScope":scope,"actualCompactGraphFrontier":across});let checkpoint=json!({"digest":digest("control.self-source-operator-search.cursor",&body)?,"body":body});Ok(json!({"state":"suspended","checkpoint":checkpoint,"progress":{"actualOriginalWitnessIndex":across.witness,"actualCompletedGraphStates":across.search.visited,"actualPendingGraphDepth":across.search.path.len(),"actualAllAlternativeGraphsCompared":false},"publicationAuthorized":false,"externalEffectsAuthorized":false,"objectiveComplete":false}))}
fn portfolio_memory_suspension(scope:&str,across:&Across,required:u64)->R<Value>{let mut result=suspension(scope,across)?;result["blocker"]=json!({"kind":"memory","minimumMemoryBytes":required,"actualExactNondominatedOperatorPortfolioRetained":true});result["progress"]["actualRenewableAlternativePortfolioRequiredMemory"]=json!(required);Ok(result)}
fn ambiguous(scope:&str,evidence:Value)->Value{json!({"state":"native-novel-source-mechanism-alternatives-unresolved","actualOriginalSearchScope":scope,"actualAlternativeEvidence":evidence,"actualIndependentEvaluationRequired":true,"complete":false,"objectiveComplete":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false})}
pub(super) fn propose(q:&Value,c:&AtomicBool)->R<Option<Value>>{
 let Some((original,persistent,controls,protected))=ancestry(q)?else{return Ok(None);};let donors=inventory(q,&protected,c)?;if donors.is_empty(){return Ok(None);}
 let snapshot=&q["snapshot"];let files=snapshot["files"].as_array().ok_or("E_SCOPE: exact currently authorized source tree")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let objective=original["actualOriginalOwnerObjective"].as_str().unwrap_or("");
 let scope=sha(&json!([snapshot["revision"],snapshot["priorCandidateTransport"],files.iter().map(|f|json!([f["path"],f["sha256"]])).collect::<Vec<_>>(),q["actualOwnedSourceConstructionHistory"]["lineageDigest"],original,persistent,controls,donors.iter().map(|d|json!([d.artifact,d.lease,d.stage["programDigest"]])).collect::<Vec<_>>()]).to_string());
 let mut across=Across::default();if q["checkpoint"]["body"]["schema"]==CURSOR{let checkpoint=&q["checkpoint"];let body=&checkpoint["body"];if body["exactSearchScope"]!=scope||checkpoint["digest"]!=digest("control.self-source-operator-search.cursor",body)?{return Err("E_INTEGRITY: original owned source and acquired mechanism continuation changed".into());}across=serde_json::from_value(body["actualCompactGraphFrontier"].clone()).map_err(|e|e.to_string())?;}
 let witnesses=original["actualOriginalFailureComponentWitnesses"].as_array().ok_or("E_SCOPE: original retained failure component witnesses")?;
 let mut work=q["grant"]["steps"].as_u64().unwrap_or(10000).min(q["grant"]["primitiveWork"].as_u64().unwrap_or(u64::MAX)).min(q["grant"]["work"].as_u64().unwrap_or(u64::MAX));
 while across.witness<witnesses.len(){
  stop(c)?;let retained=super::super::resident_bytes(&json!(across.selected))?.saturating_mul(2);if retained>memory/4{return Ok(Some(portfolio_memory_suspension(&scope,&across,retained.saturating_mul(4))?));}
  if work==0{return Ok(Some(suspension(&scope,&across)?));}
  let current=match target(q,&witnesses[across.witness],memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Some(suspension(&scope,&across)?)),Err(e)=>return Err(e)};
  let Some(t)=current else{across.witness+=1;across.search=Search::default();work-=1;continue;};
  let selection=choose_graph(&t.input,&t.output,objective,t.path,t.symbol,&t.signature,&donors,q,&persistent,&controls,std::mem::take(&mut across.search),&mut work,c)?;
  match selection{Selection::Pending(next)=>{across.search=next;return Ok(Some(suspension(&scope,&across)?));},Selection::PendingMemory(next,required)=>{across.search=next;return Ok(Some(portfolio_memory_suspension(&scope,&across,required)?));},Selection::Complete(alternatives,visited)=>{
   across.visited=across.visited.saturating_add(visited);
   for alternative in alternatives{
    let pass=&alternative.prior_pass;
    if across.selected.iter().any(|v|v.alternative.prior_pass!=*pass&&pass.is_subset(&v.alternative.prior_pass)){continue;}
    across.selected.retain(|v|v.alternative.prior_pass==*pass||!v.alternative.prior_pass.is_subset(pass));
    let location=sha(&json!([t.path,t.symbol]).to_string());
    if across.selected.iter().any(|v|v.location==location&&v.alternative.identity==alternative.identity){continue;}
    let evidence=json!({"actualCanonicalComposedGraphIdentity":alternative.identity,"actualOriginalTypedCallableSignatureDigest":signature_pin(&t.signature),"actualHistoricalWholeObjectiveSelectionEvidence":{"actualExactSameGraphPriorPassingIdentities":alternative.prior_pass,"actualExactPriorWorkerReceiptPins":alternative.prior_witnesses,"actualDonorQualificationNotWholeGraphQualification":true}});
    across.selected.push(SelectedTarget{witness:across.witness,location,alternative,evidence});
   }
  }}across.witness+=1;
  let retained=super::super::resident_bytes(&json!(across.selected))?.saturating_mul(2);if retained>memory/4{return Ok(Some(portfolio_memory_suspension(&scope,&across,retained.saturating_mul(4))?));}
 }
 if across.selected.len()>1{return Ok(Some(ambiguous(&scope,json!({"actualComparableAlternativeRepresentatives":across.selected,"actualEnumeratedSourceGraphStates":across.visited,"actualAllAdmittedTypedAssignmentsExamined":true}))));}
 let Some(mut selected)=across.selected.pop()else{return Ok(None);};selected.evidence["actualHistoricalWholeObjectiveSelectionEvidence"]["actualEnumeratedSourceGraphStates"]=json!(across.visited);selected.evidence["actualHistoricalWholeObjectiveSelectionEvidence"]["actualAllAdmittedTypedAssignmentsExamined"]=json!(true);
 let Some(t)=target(q,&witnesses[selected.witness],memory,c)?else{return Err("E_INTEGRITY: selected original callable changed".into());};
 let Target{path,symbol,file,source,linked,signature,input,..}=t;let binding=&linked["binding"];let body=binding["originalBody"].as_str().ok_or("E_SCOPE: original selected callable body")?;let projection=binding["returnProjection"].as_str().ok_or("E_SCOPE: original selected return projection")?;let parameters=signature["parameters"].as_object().ok_or("E_SCOPE: original selected typed parameters")?;
 let plan=rebuild(&input,&donors,&selected.alternative.choices,c)?;let terminal=plan.slots.get(selected.alternative.terminal).ok_or("E_INTEGRITY: selected original terminal")?.clone();
  let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":plan.functions,"body":{"op":"let","bindings":plan.bindings,"body":terminal.expr}});analysis::pure_closed(&program)?;
  let pid=digest("control.engineering.source",&program)?;let name=format!("control_synthesized_operator_{}",&pid[..20]);let module=format!("crate::{name}");
  let root=linked["crateRoot"].as_str().ok_or("E_SCOPE: exact original compiler crate root")?;if !allowed(root){return Ok(None);}
  let Some(root_file)=files.iter().find(|f|f["path"]==root)else{return Ok(None);};let root_source=root_file["source"].as_str().ok_or("E_SCOPE: exact original private module owner")?;
  let Some((dir,_))=root.rsplit_once('/')else{return Ok(None);};let new_path=format!("{dir}/{name}.rs");if root_source.contains(&name)||files.iter().any(|f|f["path"]==new_path){return Ok(None);}
  let mut compiled=match mechanism_rust::compile(&program){Ok(v)=>v,Err(_)=>return Ok(None)};let needs_json=projection=="json"||parameters.values().any(|v|matches!(v.as_str(),Some("Value"|"BorrowedValue")));if needs_json{compiled.push_str(JSON_BRIDGE);}
  let mut checks=Vec::new();for(role,shape)in &plan.input_guards{let Some(test)=guard(shape,"nested")else{checks.clear();break;};checks.push(format!("fields.get({}).is_some_and(|nested|{test})",string(role)));}
  if checks.len()!=plan.input_guards.len(){return Ok(None);}
  let checks=if checks.is_empty(){"true".into()}else{checks.join("&&")};
  compiled.push_str(&format!("\npub(super) fn candidate(input:&V)->R{{let V::Record(fields)=input else{{return Err(\"original typed input boundary\".into());}};if !({checks}){{return Err(\"original role structural mismatch\".into());}}solve(input)}}\n"));
  let args=parameters.iter().map(|(name,ty)|{if syn::parse_str::<syn::Ident>(name).is_err(){return None;}Some(format!("({}, {})",string(name),typed_input_expr(ty.as_str()?,name,&module)?))}).collect::<Option<Vec<_>>>();let Some(args)=args else{return Ok(None);};
  let Some(result)=target_result(projection,&module)else{return Ok(None);};let mut local=format!("control_source_operator_candidate_{}",&pid[..16]);while source.contains(&local){local.push('_');}
  let result=result.replace("candidate",&local);
  if (compiled.len()as u64).saturating_mul(4)>memory/4{across.selected.push(selected);return Ok(Some(suspension(&scope,&across)?));}
  let replacement=format!("{{\n let {local}=(||->std::result::Result<{module}::V,std::string::String>{{ {module}::candidate(&{module}::record(vec![{}])) }})();\n {result}\n {body}\n}}",args.join(","));
  let start=binding["bodyStartByte"].as_u64().ok_or("E_SCOPE: original callable body start")?as usize;let end=binding["bodyEndByte"].as_u64().ok_or("E_SCOPE: original callable body extent")?as usize;
  if source.get(start..end)!=Some(body){return Err("E_INTEGRITY: exact original callable preimage changed".into());}
  let revised=format!("{}{replacement}{}",&source[..start],&source[end..]);let insertion=format!("\nmod {name};\n");
  let mut tx=vec![json!({"path":path,"beforeSource":source,"beforeSha256":sha(source),"afterSource":if path==root{format!("{revised}{insertion}")}else{revised.clone()},"afterSha256":if path==root{sha(&format!("{revised}{insertion}"))}else{sha(&revised)}})];
  if path!=root{tx.push(json!({"path":root,"beforeSource":root_source,"beforeSha256":sha(root_source),"afterSource":format!("{root_source}{insertion}"),"afterSha256":sha(&format!("{root_source}{insertion}"))}));}
  tx.push(json!({"path":new_path,"beforeSource":Value::Null,"beforeSha256":Value::Null,"afterSource":compiled,"afterSha256":sha(&compiled)}));
  let mut migration=json!({"actualOriginalSourceCallable":symbol,"actualOriginalSourceFile":path,"actualCurrentSourceFileSha256":file["sha256"],"actualOriginalLinkedSourceProgramDigest":binding["programDigest"],"actualOriginalSourceClosure":linked["sourceClosure"],"actualOriginalTypedCallableSignature":signature,"actualIndependentlyAcquiredSourceMechanismDag":plan.links,"actualNovelComposedProgramDigest":pid,"actualNewPrivateSourceModule":new_path,"actualNewModuleOwner":root,"actualExistingExternalSignaturesPreserved":true,"actualOriginalImplementationRetainedAsTypedFailureFallback":true,"actualFreshCompilerAndIndependentConnectionQualificationRequired":true,"actualNoAmbientEffectGranted":true});
  for(k,v)in selected.evidence.as_object().into_iter().flatten(){migration[k]=v.clone();}
  let candidate=json!({"schema":"asterion.control.novel-source-defined-operator-evolution/1","state":"native-isolated-novel-source-operator-candidate","actualOwnedSourceConstructionRoute":"novel-source-defined-qualified-operator-composition","isolatedSourceTransaction":{"sourceEdits":tx,"independentAcceptanceSourcesModified":false},"actualSourceMechanismMigration":migration,
   "actualIndependentEvaluationPlan":{"actualRecheckPersistentOriginalObjectiveIdentityPins":persistent,"actualRecheckStillPassingControlIdentityPins":controls,"actualSeparatelyAuthoredFreshObjectiveCasesRequired":true,"actualIndependentlyObservedMechanismReplacementStillUnqualified":true,"actualWholeCandidateExecutionAndInterfaceValidationRequired":true,"actualNativeResourceAndFallbackBehaviorQualificationRequired":true,"actualHeldOracleValuesUsedInSynthesis":false},
   "actualExactRecoverablePredecessor":{"actualBuiltSourceIdentity":snapshot["revision"],"actualPriorCandidateTransport":snapshot["priorCandidateTransport"]},"actualOriginalFailureComponentScope":original,"originalInstalledSourceIdentity":snapshot["revision"],"actualCandidateCompilerExecutionEstablished":false,"independentOriginalBehaviorPreservationEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"complete":true,"objectiveComplete":false});

 Ok(Some(candidate))
}
