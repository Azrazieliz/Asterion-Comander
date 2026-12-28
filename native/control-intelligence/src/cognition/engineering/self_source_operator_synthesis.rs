//! Compose genuinely new source-defined mechanisms from independently
//! acquired current source carriers for a persistently failing owned-source
//! objective. No held oracle labels, new qualification, activation or build.
//! The existing native source compiler emits an isolated private Rust module;
//! an exact original pure callable is the typed migration boundary.
use super::super::{analysis,digest,mechanism_linker,mechanism_rust,rust_linker,source_projection};
use crate::cognition::native_skill;
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet,VecDeque},sync::atomic::{AtomicBool,Ordering}};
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
fn sensitive(s:&str)->bool{let s=s.to_ascii_lowercase();["authoriz","permission","ownerreview","owner_review","allowlist","denylist","activation","privilege","authentication","credential","secret","securityexception","e_scope","e_provenance"].iter().any(|a|s.contains(a))}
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
struct Slot{role:String,shape:Value,expr:Value,origin:BTreeSet<String>,stage:Option<usize>}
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
fn choose_graph(initial:&BTreeMap<String,Value>,expected:&Value,objective:&str,symbol:&str,donors:&[Donor],q:&Value,c:&AtomicBool)->R<Option<(Plan,Slot)>>{
 let start=Plan{slots:initial.iter().map(|(role,shape)|Slot{role:role.clone(),shape:shape.clone(),expr:json!({"op":"input","path":format!("/{}",esc(role))}),origin:BTreeSet::from([role.clone()]),stage:None}).collect(),used:BTreeSet::new(),content:BTreeSet::new(),functions:BTreeMap::new(),bindings:vec![],links:vec![],used_inputs:BTreeSet::new(),input_guards:BTreeMap::new()};
 let mut frontier=VecDeque::from([start]);let mut seen=BTreeSet::new();let mut solutions=BTreeMap::<String,(Plan,Slot)>::new();let mut best_depth=None;
 let mut work=q["grant"]["steps"].as_u64().unwrap_or(10000);let max_memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20)/5;let mut resident=0u64;
 while let Some(plan)=frontier.pop_front(){
  stop(c)?;if best_depth.is_some_and(|d|plan.bindings.len()>=d){continue;}
  for donor in donors{
   stop(c)?;if work==0{return Ok(None);}work-=1;
   if plan.used.contains(&donor.artifact)||!plan.content.is_disjoint(&donor.content){continue;}
   let mut args=BTreeMap::new();let mut original=BTreeSet::new();let mut uses_prior=false;let mut links=Vec::new();let mut guards=plan.input_guards.clone();let mut used_slots=BTreeSet::new();
   for(role,required)in &donor.contract{
    let choices=plan.slots.iter().enumerate().filter(|(_,s)|canon(&s.role)==canon(role)&&
      (native_skill::compatible(&s.shape,required)||s.stage.is_none()&&s.shape["kind"]=="any"&&required["optional"]!=true)).collect::<Vec<_>>();
    let [(at,slot)]=choices.as_slice()else{break;};if !used_slots.insert(*at){break;}
    if slot.stage.is_none()&&slot.shape["kind"]=="any"{if guards.get(&slot.role).is_some_and(|prior|prior!=required){break;}guards.insert(slot.role.clone(),required.clone());}
    uses_prior|=slot.stage.is_some();args.insert(role.clone(),slot.expr.clone());original.extend(slot.origin.iter().cloned());
    links.push(json!({"actualConsumerInputRole":role,"actualProducerRole":slot.role,"actualProducerStage":slot.stage,"actualConsumerRequiredShape":required,"actualProducerObservedShape":slot.shape}));
   }
   if args.len()!=donor.contract.len()||!plan.bindings.is_empty()&&!uses_prior{continue;}
   let index=plan.bindings.len();let alias=format!("native_evolved_role_{index}");
   let(ns,entry)=mechanism_linker::link(&donor.stage["program"],&format!("self-source-operator:{index}:{}",donor.artifact))?;
   let mut current=plan.clone();current.input_guards=guards;current.used.insert(donor.artifact.clone());current.content.extend(donor.content.iter().cloned());current.functions.extend(ns);
   current.bindings.push(json!({"name":alias,"value":{"op":"call","name":entry,"args":[{"op":"record","fields":args}]}}));
   current.links.push(json!({"actualNewStage":index,"actualRetainedQualifiedArtifact":donor.artifact,"actualSourceCarrierProgramDigest":donor.stage["programDigest"],"actualExactOwnerRetainedLease":donor.lease,"actualNamedTypedConnections":links}));
   current.used_inputs.extend(original.iter().cloned());
   for(role,shape)in &donor.outputs{
    if shape["optional"]==true||shape["nullable"]==true{continue;}
    let slot=Slot{role:role.clone(),shape:shape.clone(),expr:json!({"op":"get","value":{"op":"var","name":alias},"path":format!("/{}",esc(role))}),origin:original.clone(),stage:Some(index)};
    current.slots.push(slot.clone());
    if current.bindings.len()>=2&&slot.origin.len()==initial.len()&&initial.keys().all(|k|slot.origin.contains(k))&&role_matches(role,objective,symbol)&&(expected["kind"]=="any"||native_skill::compatible(shape,expected)){
     best_depth=Some(current.bindings.len());let identity=sha(&json!([current.bindings,current.functions,slot.expr]).to_string());
     solutions.insert(identity,(current.clone(),slot));
    }
   }
   if best_depth.is_some(){continue;}
   let identity=sha(&json!([current.links,current.bindings]).to_string());if !seen.insert(identity){continue;}
   let cost=super::super::resident_bytes(&json!([current.bindings,current.functions,current.links]))?.saturating_mul(2);
   if cost>max_memory.saturating_sub(resident){return Ok(None);}resident+=cost;frontier.push_back(current);
  }
  if solutions.len()>1{return Ok(None);}
 }
 Ok(if solutions.len()==1{solutions.into_values().next()}else{None})
}
fn typed_input_expr(ty:&str,name:&str,module:&str)->Option<String>{Some(match ty{
 "Bool"=>format!("{module}::V::Bool({name})"),"I64"=>format!("{module}::V::Int({name})"),"I32"=>format!("{module}::V::Int(i64::from({name}))"),
 "U64"=>format!("match i64::try_from({name}) {{ Ok(v)=>{module}::V::Int(v),Err(_)=>{module}::V::UInt({name}) }}"),"U32"=>format!("{module}::V::Int(i64::from({name}))"),
 "Usize"=>format!("match i64::try_from({name}) {{ Ok(v)=>{module}::V::Int(v),Err(_)=>{module}::V::UInt({name} as u64) }}"),"String"|"Str"=>format!("{module}::V::Text({name}.to_owned())"),"Value"=>format!("{module}::from_json(&{name})?"),"BorrowedValue"=>format!("{module}::from_json({name})?"),_=>return None})}
fn target_result(projection:&str,module:&str)->Option<String>{Some(match projection{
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
const JSON_BRIDGE:&str=r#"
pub(super) fn from_json(v:&serde_json::Value)->Result<V,String>{Ok(match v{
serde_json::Value::Null=>V::Null,serde_json::Value::Bool(x)=>V::Bool(*x),serde_json::Value::Number(n)=>if let Some(x)=n.as_i64(){V::Int(x)}else if let Some(x)=n.as_u64(){V::UInt(x)}else{let x=n.as_f64().filter(|x|x.is_finite()).ok_or("original JSON number outside native exact input")?;V::Float(if x==0.0{0}else{x.to_bits()})},
serde_json::Value::String(x)=>V::Text(x.clone()),serde_json::Value::Array(a)=>V::List(a.iter().map(from_json).collect::<Result<Vec<_>,String>>()?),serde_json::Value::Object(o)=>V::Record(o.iter().map(|(k,v)|Ok((k.clone(),from_json(v)?))).collect::<Result<BTreeMap<_,_>,String>>()?)})}
pub(super) fn to_json(v:V)->Option<serde_json::Value>{Some(match v{
V::Null=>serde_json::Value::Null,V::Bool(v)=>serde_json::Value::Bool(v),V::Int(v)=>serde_json::json!(v),V::UInt(v)=>serde_json::json!(v),V::Float(v)=>serde_json::Value::Number(serde_json::Number::from_f64(f64::from_bits(v))?),V::Text(v)=>serde_json::Value::String(v),
V::List(v)=>serde_json::Value::Array(v.into_iter().map(to_json).collect::<Option<Vec<_>>>()?),V::Record(v)=>serde_json::Value::Object(v.into_iter().map(|(k,v)|Some((k,to_json(v)?))).collect::<Option<serde_json::Map<String,serde_json::Value>>>()?)})}
"#;
pub(super) fn propose(q:&Value,c:&AtomicBool)->R<Option<Value>>{
 let Some((original,persistent,controls,protected))=ancestry(q)?else{return Ok(None);};let donors=inventory(q,&protected,c)?;if donors.len()<2{return Ok(None);}
 let snapshot=&q["snapshot"];let files=snapshot["files"].as_array().ok_or("E_SCOPE: exact currently authorized source tree")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let objective=original["actualOriginalOwnerObjective"].as_str().unwrap_or("");let mut proposals=BTreeMap::new();
 for witness in original["actualOriginalFailureComponentWitnesses"].as_array().into_iter().flatten(){
  stop(c)?;if witness["actualRuntimeDefectEstablished"]!=false||!hex(&witness["originalFileSha256"]){continue;}
  let Some(path)=witness["originalFilePath"].as_str().filter(|p|allowed(p))else{continue;};let Some(symbol)=witness["originalSymbol"].as_str().and_then(|s|s.rsplit("::").next())else{continue;};
  if syn::parse_str::<syn::Ident>(symbol).is_err(){continue;}
  let Some(file)=files.iter().find(|f|f["path"]==path)else{continue;};let source=file["source"].as_str().ok_or("E_SCOPE: exact original source callable")?;if sha(source)!=file["sha256"]{return Err("E_INTEGRITY: current owned source bytes changed".into());}
  let history=&q["actualOwnedSourceConstructionHistory"]["latestToEarliest"][0]["actualCandidateChangedSourcePins"];
  if file["sha256"]!=witness["originalFileSha256"]&&!(history[path]["beforeSha256"]==witness["originalFileSha256"]&&history[path]["afterSha256"]==file["sha256"]){continue;}
  let linked=match rust_linker::import(snapshot,path,symbol,memory/3,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>continue};
  let binding=&linked["binding"];let Some(body)=binding["originalBody"].as_str().filter(|b|!sensitive(b))else{continue;};
  let Some(projection)=binding["returnProjection"].as_str()else{continue;};
  let parsed=match syn::parse_file(source){Ok(v)=>v,Err(_)=>continue};let profiles=source_projection::rust_declaration_profiles(&parsed,c)?;let Some(signature)=profiles.get(symbol)else{continue;};
  let Some(parameters)=signature["parameters"].as_object()else{continue;};if parameters.is_empty(){continue;}
  let Some(input)=signature["inputProjection"]["shape"]["fields"].as_object()else{continue;};let input=input.iter().map(|(k,v)|(k.clone(),source_shape(v))).collect::<BTreeMap<_,_>>();let output=source_shape(&signature["returnProjection"]["shape"]);
  let Some((plan,terminal))=choose_graph(&input,&output,objective,symbol,&donors,q,c)?else{continue;};
  let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":plan.functions,"body":{"op":"let","bindings":plan.bindings,"body":terminal.expr}});analysis::pure_closed(&program)?;
  let pid=digest("control.engineering.source",&program)?;let name=format!("control_synthesized_operator_{}",&pid[..20]);let module=format!("crate::{name}");
  let root=linked["crateRoot"].as_str().ok_or("E_SCOPE: exact original compiler crate root")?;if !allowed(root){continue;}
  let Some(root_file)=files.iter().find(|f|f["path"]==root)else{continue;};let root_source=root_file["source"].as_str().ok_or("E_SCOPE: exact original private module owner")?;
  let Some((dir,_))=root.rsplit_once('/')else{continue;};let new_path=format!("{dir}/{name}.rs");if root_source.contains(&name)||files.iter().any(|f|f["path"]==new_path){continue;}
  let mut compiled=match mechanism_rust::compile(&program){Ok(v)=>v,Err(_)=>continue};let needs_json=projection=="json"||parameters.values().any(|v|matches!(v.as_str(),Some("Value"|"BorrowedValue")));if needs_json{compiled.push_str(JSON_BRIDGE);}
  let mut checks=Vec::new();for(role,shape)in &plan.input_guards{let Some(test)=guard(shape,"nested")else{checks.clear();break;};checks.push(format!("fields.get({}).is_some_and(|nested|{test})",string(role)));}
  if checks.len()!=plan.input_guards.len(){continue;}
  let checks=if checks.is_empty(){"true".into()}else{checks.join("&&")};
  compiled.push_str(&format!("\npub(super) fn candidate(input:&V)->R{{let V::Record(fields)=input else{{return Err(\"original typed input boundary\".into());}};if !({checks}){{return Err(\"original role structural mismatch\".into());}}solve(input)}}\n"));
  let args=parameters.iter().map(|(name,ty)|{if syn::parse_str::<syn::Ident>(name).is_err(){return None;}Some(format!("({}, {})",string(name),typed_input_expr(ty.as_str()?,name,&module)?))}).collect::<Option<Vec<_>>>();let Some(args)=args else{continue;};
  let Some(result)=target_result(projection,&module)else{continue;};let mut local=format!("control_source_operator_candidate_{}",&pid[..16]);while source.contains(&local){local.push('_');}
  let result=result.replace("candidate",&local);
  if (compiled.len()as u64).saturating_mul(4)>memory/4{continue;}
  let replacement=format!("{{\n let {local}=(||->std::result::Result<{module}::V,std::string::String>{{ {module}::candidate(&{module}::record(vec![{}])) }})();\n {result}\n {body}\n}}",args.join(","));
  let start=binding["bodyStartByte"].as_u64().ok_or("E_SCOPE: original callable body start")?as usize;let end=binding["bodyEndByte"].as_u64().ok_or("E_SCOPE: original callable body extent")?as usize;
  if source.get(start..end)!=Some(body){return Err("E_INTEGRITY: exact original callable preimage changed".into());}
  let revised=format!("{}{replacement}{}",&source[..start],&source[end..]);let insertion=format!("\nmod {name};\n");
  let mut tx=vec![json!({"path":path,"beforeSource":source,"beforeSha256":sha(source),"afterSource":if path==root{format!("{revised}{insertion}")}else{revised.clone()},"afterSha256":if path==root{sha(&format!("{revised}{insertion}"))}else{sha(&revised)}})];
  if path!=root{tx.push(json!({"path":root,"beforeSource":root_source,"beforeSha256":sha(root_source),"afterSource":format!("{root_source}{insertion}"),"afterSha256":sha(&format!("{root_source}{insertion}"))}));}
  tx.push(json!({"path":new_path,"beforeSource":Value::Null,"beforeSha256":Value::Null,"afterSource":compiled,"afterSha256":sha(&compiled)}));
  let migration=json!({"actualOriginalSourceCallable":symbol,"actualOriginalSourceFile":path,"actualCurrentSourceFileSha256":file["sha256"],"actualOriginalLinkedSourceProgramDigest":binding["programDigest"],"actualOriginalSourceClosure":linked["sourceClosure"],"actualOriginalTypedCallableSignature":signature,"actualIndependentlyAcquiredSourceMechanismDag":plan.links,"actualNovelComposedProgramDigest":pid,"actualNewPrivateSourceModule":new_path,"actualNewModuleOwner":root,"actualExistingExternalSignaturesPreserved":true,"actualOriginalImplementationRetainedAsTypedFailureFallback":true,"actualFreshCompilerAndIndependentConnectionQualificationRequired":true,"actualNoAmbientEffectGranted":true});
  let candidate=json!({"schema":"asterion.control.novel-source-defined-operator-evolution/1","state":"native-isolated-novel-source-operator-candidate","actualOwnedSourceConstructionRoute":"novel-source-defined-qualified-operator-composition","isolatedSourceTransaction":{"sourceEdits":tx,"independentAcceptanceSourcesModified":false},"actualSourceMechanismMigration":migration,
   "actualIndependentEvaluationPlan":{"actualRecheckPersistentOriginalObjectiveIdentityPins":persistent,"actualRecheckStillPassingControlIdentityPins":controls,"actualSeparatelyAuthoredFreshObjectiveCasesRequired":true,"actualIndependentlyObservedMechanismReplacementStillUnqualified":true,"actualWholeCandidateExecutionAndInterfaceValidationRequired":true,"actualNativeResourceAndFallbackBehaviorQualificationRequired":true,"actualHeldOracleValuesUsedInSynthesis":false},
   "actualExactRecoverablePredecessor":{"actualBuiltSourceIdentity":snapshot["revision"],"actualPriorCandidateTransport":snapshot["priorCandidateTransport"]},"actualOriginalFailureComponentScope":original,"originalInstalledSourceIdentity":snapshot["revision"],"actualCandidateCompilerExecutionEstablished":false,"independentOriginalBehaviorPreservationEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"complete":true,"objectiveComplete":false});
  proposals.insert(sha(&json!([path,symbol,pid]).to_string()),candidate);if proposals.len()>1{return Ok(None);}
 }
 Ok(proposals.into_values().next())
}
