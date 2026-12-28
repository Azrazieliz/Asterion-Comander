//! Compose independently qualified procedures from distinct original
//! experience families into a new higher-order native computation. The
//! learner invents control/dataflow over current source collections rather
//! than locating a predefined complete application or domain handler.
use super::{sha,st,R,engineering,native_skill,graph_operator,transition_lift,inverse_lift::{self,Port}};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: higher-order acquired native procedure".into())}else{Ok(())}}
fn var(s:&str)->Value{json!({"op":"var","name":s})}
fn input(p:&str)->Value{json!({"op":"input","path":p})}
fn get(v:Value,p:&str)->Value{if p.is_empty(){v}else{json!({"op":"get","value":v,"path":p})}}
fn fields(v:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":v})}
fn array(items:Vec<Value>)->Value{json!({"op":"array","items":items})}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn matches(a:&Value,b:&Value)->bool{native_skill::compatible(a,b)}
fn possible(a:&Value,b:&Value)->bool{matches(a,b)||matches(b,a)}
#[derive(Clone)]
struct Donor{name:String,digest:String,source_rows:Vec<String>,assessment:BTreeSet<String>,families:BTreeSet<String>,programs:BTreeSet<String>,inputs:Vec<Port>,outputs:Vec<Port>}
fn supports(cap:&Value)->BTreeSet<String>{
 let b=&cap["body"];let mut result=BTreeSet::new();
 let stage=b["stages"].as_array().into_iter().flatten().flat_map(|s|s["originalEvidenceSources"].as_array().into_iter().flatten()).filter(|r|r["supportKind"]=="independent-assessment");
 let whole=std::iter::once(&b["wholeGraphIndependentAssessmentSource"]).filter(|r|r["supportKind"]=="independent-assessment");
 for r in stage.chain(whole){result.extend(r["sourceSha256"].as_str().map(str::to_owned));result.extend(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 result
}
fn donors(q:&Value,corpus:&Value,c:&AtomicBool)->R<Vec<Donor>>{
 let mut out=vec![];for(name,cap)in q["skills"].as_object().into_iter().flatten(){
  stop(c)?;if !name.starts_with("project:")&&!name.starts_with("transient-study:")||!inverse_lift::complete_forward_qualified(cap){continue;}
  let b=&cap["body"];let Some(stages)=b["stages"].as_array()else{continue;};let(mut source_rows,mut families,mut programs)=(vec![],BTreeSet::new(),BTreeSet::new());
  for stage in stages{
   let id=format!("acquired-skill:{name}:{}:{}",cap["digest"],stage["id"]);
   let Some(row)=corpus.as_array().into_iter().flatten().find(|r|r["sourceRoot"]==id&&r["program"]==stage["program"])else{source_rows.clear();break;};
   source_rows.push(sha(&row.to_string()));families.insert(sha(&stage["sourceObjective"].to_string()));programs.insert(stage["programDigest"].as_str().unwrap_or("").to_owned());
  }
  if source_rows.len()!=stages.len(){continue;}let assessment=supports(cap);if assessment.is_empty(){continue;}
  native_skill::validate_capsule(cap)?;let mut inputs=vec![];let mut available=true;
  for(k,s)in b["externalInputShape"]["fields"].as_object().into_iter().flatten(){if inverse_lift::required(s,&format!("/{}",esc(k)),&mut inputs,0).is_none(){available=false;break;}}
  if !available||inputs.is_empty(){continue;}
  let mut outputs=vec![];for(k,s)in b["outputShape"]["fields"].as_object().into_iter().flatten(){inverse_lift::readable(s,&format!("/{}",esc(k)),&mut outputs,0,c)?;}
  if outputs.is_empty(){continue;}out.push(Donor{name:name.clone(),digest:cap["digest"].as_str().unwrap_or("").into(),source_rows,assessment,families,programs,inputs,outputs});
 }Ok(out)
}
fn different(a:&Donor,b:&Donor)->bool{a.digest!=b.digest&&a.assessment.is_disjoint(&b.assessment)&&a.families.is_disjoint(&b.families)&&a.programs.is_disjoint(&b.programs)}
fn donor_ref(d:&Donor)->Value{json!({"capabilityId":d.name,"capsuleDigest":d.digest,"actualOriginalStageInventoryDigests":d.source_rows,"actualIndependentOutcomeContentPins":d.assessment,"actualOriginalProcedureFamilyIdentities":d.families})}
#[derive(Clone)]struct Alternative{info:Value,shape:Value}
fn ordered_modes(a:&Donor,domain:&Port,item:&[Port])->Vec<Alternative>{
 let mut out=vec![];for p in &a.outputs{
  out.push(Alternative{info:json!({"mode":"map","firstOutput":p.path}),shape:json!({"kind":"array","item":p.shape})});
  if p.shape["kind"]=="array"&&p.shape["nullable"]!=true{out.push(Alternative{info:json!({"mode":"flat-map","firstOutput":p.path}),shape:p.shape.clone()});}
  if p.shape["kind"]=="boolean"&&p.shape["nullable"]!=true{out.push(Alternative{info:json!({"mode":"filter","firstOutput":p.path}),shape:domain.shape.clone()});}
  // Elementwise chaining composes two algorithms at each occurrence.
  out.push(Alternative{info:json!({"mode":"element-chain","firstOutput":p.path}),shape:p.shape.clone()});
  // A Boolean first procedure is also an executable routing decision
  // for a different learned transformation on the actual original item.
  if p.shape["kind"]=="boolean"&&p.shape["nullable"]!=true{for port in item.iter().filter(|r|r.path.is_empty()){out.push(Alternative{info:json!({"mode":"conditional-element-chain","firstOutput":p.path}),shape:port.shape.clone()});}}
 }out
}
fn options(role:&Port,current:&[Port],item:&[Port],derived:Option<&Value>)->Vec<Value>{
 let mut out=vec![];for p in current.iter().filter(|p|matches(&p.shape,&role.shape)){out.push(json!({"path":format!("source:{}",p.path),"literalRolePreference":inverse_lift::preference(&p.path,&role.path)}));}
 for p in item.iter().filter(|p|matches(&p.shape,&role.shape)){out.push(json!({"path":format!("item:{}",p.path),"literalRolePreference":inverse_lift::preference(&p.path,&role.path)}));}
 if derived.is_some_and(|s|matches(s,&role.shape)){out.push(json!({"path":"derived:","literalRolePreference":0}));}
 out.sort_by_key(|r|(std::cmp::Reverse(r["literalRolePreference"].as_u64().unwrap_or(0)),r["path"].as_str().unwrap_or("").to_owned()));out
}
pub(super) fn available(q:&Value,mapping:&Value)->bool{
 fn collection(v:&Value)->bool{v["kind"]=="array"||v["fields"].as_object().into_iter().flatten().any(|(_,v)|collection(v))}
 q["skills"].as_object().into_iter().flatten().filter(|(_,cap)|inverse_lift::complete_forward_qualified(cap)).take(2).count()>=2&&mapping["inputRoles"].as_array().into_iter().flatten().any(|r|collection(&r["shape"]))
}
pub(super) fn inventory(q:&Value,mapping:&Value,corpus:&Value,c:&AtomicBool)->R<Vec<Value>>{
 let current=inverse_lift::current(mapping,c)?;let donors=donors(q,corpus,c)?;let mut plans=vec![];let mut extent=0u64;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 for domain in current.iter().filter(|p|p.shape["kind"]=="array"&&p.shape["nullable"]!=true&&p.shape["item"]["kind"]!="unobserved"){
  stop(c)?;let mut item=vec![];inverse_lift::readable(&domain.shape["item"],"",&mut item,0,c)?;
  for a in &donors{stop(c)?;let mut first=vec![];let mut uses_item=false;let mut valid=true;
   for r in &a.inputs{let choices=options(r,&current,&item,None);if choices.is_empty(){valid=false;break;}uses_item|=choices.iter().any(|x|x["path"].as_str().is_some_and(|p|p.starts_with("item:")));first.push(json!({"role":format!("first:{}",r.path),"options":choices}));}
   if !valid||!uses_item{continue;}
   // Equivalent intermediate typed interfaces share the role inventory,
   // but each distinct executable control-flow alternative remains open.
   let mut intermediate=BTreeMap::<String,Vec<Alternative>>::new();for mode in ordered_modes(a,domain,&item){
    let elementwise=matches!(mode.info["mode"].as_str(),Some("element-chain"|"conditional-element-chain"));
    intermediate.entry(json!([elementwise,mode.shape]).to_string()).or_default().push(mode);
   }
   for modes in intermediate.into_values(){
    let shape=&modes[0].shape;let elementwise=matches!(modes[0].info["mode"].as_str(),Some("element-chain"|"conditional-element-chain"));
    for b in donors.iter().filter(|b|different(a,b)){
     stop(c)?;let mut choices=first.clone();let mut uses_derived=false;let mut available=true;
     for r in &b.inputs{let options=options(r,&current,if elementwise{&item}else{&[]},Some(shape));if options.is_empty(){available=false;break;}
      uses_derived|=options.iter().any(|x|x["path"]=="derived:");choices.push(json!({"role":format!("second:{}",r.path),"options":options}));}
     if !available||!uses_derived{continue;}
     let target=&mapping["outputShape"];let terminal=b.outputs.iter().filter(|p|if elementwise{target["kind"]=="array"&&possible(&p.shape,&target["item"])}else{possible(&p.shape,target)})
      .map(|p|json!({"path":p.path,"literalRolePreference":inverse_lift::preference(&p.path,mapping["fieldRole"].as_str().unwrap_or(""))})).collect::<Vec<_>>();
     if terminal.is_empty(){continue;}
     choices.push(json!({"role":"firstMode","options":modes.iter().map(|m|json!({"path":m.info.to_string(),"literalRolePreference":0})).collect::<Vec<_>>()}));
     choices.push(json!({"role":"terminalOutput","options":terminal}));choices.sort_by_key(|r|(r["options"].as_array().map_or(0,Vec::len),r["role"].as_str().unwrap_or("").to_owned()));
     let body=json!({"first":donor_ref(a),"second":donor_ref(b),"domainInputPath":domain.path,"actualIntermediateShape":shape,"actualElementwiseComposition":elementwise,"bindings":choices});
     let bytes=engineering::resident_bytes(&body)?.saturating_mul(2);let next=extent.saturating_add(bytes);
     if next>memory/2{return Err(format!("E_RESOURCE: native higher-order source role inventory needs at least {} physical bytes for this frontier",next.saturating_mul(2)));}
     extent=next;let digest=sha(&body.to_string());plans.push(json!({"body":body,"digest":digest}));
    }
   }
  }
 }
 plans.sort_by_key(|p|{let b=&p["body"];let rank=b["bindings"].as_array().into_iter().flatten().map(|r|r["options"].as_array().into_iter().flatten().filter_map(|v|v["literalRolePreference"].as_u64()).max().unwrap_or(0)).sum::<u64>();(std::cmp::Reverse(rank),p["digest"].as_str().unwrap_or("").to_owned())});
 Ok(plans)
}
fn expression(source:&str,item:&str,derived:&str)->R<Value>{if let Some(path)=source.strip_prefix("source:"){Ok(input(path))}else if let Some(path)=source.strip_prefix("item:"){Ok(get(var(item),path))}else if source=="derived:"{Ok(var(derived))}else{Err("E_INTEGRITY: original composed native role source".into())}}
fn build_forward(cap:&Value,output:&str,selected:&BTreeMap<String,String>,prefix:&str,item:&str,derived:&str,identity:&str)->R<(BTreeMap<String,Value>,Value,Value)>{
 let mut adapter=BTreeMap::new();let mut args=BTreeMap::new();
 for(i,(key,path))in selected.iter().filter(|(k,_)|k.starts_with(prefix)).enumerate(){let local=format!("r{i}");adapter.insert(key.strip_prefix(prefix).unwrap().to_owned(),format!("/{local}"));args.insert(local,expression(path,item,derived)?);}
 let namespace=format!("{identity}:{prefix}");let program=graph_operator::build_external(cap,output,&adapter,&sha(&namespace))?;
 let (functions,callable)=engineering::link_pure_mechanism(&program,&format!("acquired-higher-order-native:{namespace}"))?;
 let invocation=json!({"op":"call","name":callable,"args":[fields(args)]});
 Ok((functions,invocation,program))
}
fn lineage(cap:&Value,basis:&Value,corpus:&Value,roots:&mut BTreeSet<String>,pins:&mut BTreeSet<String>,support:&mut BTreeMap<String,Value>)->R<()>{
 if cap["digest"]!=basis["capsuleDigest"]||!inverse_lift::complete_forward_qualified(cap)||json!(supports(cap))!=basis["actualIndependentOutcomeContentPins"]{return Err("E_INTEGRITY: original independently qualified composition donor changed".into());}
 for p in basis["actualOriginalStageInventoryDigests"].as_array().into_iter().flatten(){let row=corpus.as_array().into_iter().flatten().find(|r|p.as_str()==Some(sha(&r.to_string()).as_str())).ok_or("E_INTEGRITY: exact higher-order original source inventory changed")?;
  roots.extend(row["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));pins.extend(row["sourceContentLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));for r in row["retainedSourceEvidence"].as_array().into_iter().flatten(){support.insert(r.to_string(),r.clone());}
 }
 let whole=&cap["body"]["wholeGraphIndependentAssessmentSource"];if whole.is_object(){roots.extend(whole["sourceId"].as_str().map(str::to_owned));pins.extend(whole["sourceSha256"].as_str().map(str::to_owned));pins.extend(whole["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));support.insert(whole.to_string(),whole.clone());}
 Ok(())
}
pub(super) fn make(q:&Value,plan:&Value,indices:&[usize],corpus:&Value)->R<Option<Value>>{
 let Some((selected,score))=transition_lift::choices(plan,indices)else{return Ok(None);};
 if !selected.iter().any(|(r,p)|r.starts_with("first:")&&p.starts_with("item:"))||!selected.iter().any(|(r,p)|r.starts_with("second:")&&p=="derived:"){return Ok(None);}
 let b=&plan["body"];let a=&q["skills"][st(&b["first"],"capabilityId")?];let z=&q["skills"][st(&b["second"],"capabilityId")?];
 let mut roots=BTreeSet::new();let mut pins=BTreeSet::new();let mut support=BTreeMap::new();lineage(a,&b["first"],corpus,&mut roots,&mut pins,&mut support)?;lineage(z,&b["second"],corpus,&mut roots,&mut pins,&mut support)?;
 if !supports(a).is_disjoint(&supports(z)){return Err("E_INTEGRITY: original independent procedure source families overlap".into());}
 let mode:Value=serde_json::from_str(selected.get("firstMode").ok_or("E_INTEGRITY: exact higher-order control choice")?).map_err(|_|"E_INTEGRITY: higher-order control choice changed")?;
 let output=selected.get("terminalOutput").ok_or("E_INTEGRITY: exact current terminal output projection")?;
 let identity=sha(&json!([plan["digest"],selected]).to_string());let item="actual_composition_occurrence";let index="actual_composition_index";let derived="actual_composition_derived";let acc="actual_composition_accumulator";
 let(mut functions,first,first_program)=build_forward(a,st(&mode,"firstOutput")?,&selected,"first:",item,derived,&identity)?;
 let(f,second,second_program)=build_forward(z,output,&selected,"second:",item,derived,&identity)?;
 for(k,v)in f{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: original linked composition callable collision".into());}}
 let domain=input(st(b,"domainInputPath")?);let choice=st(&mode,"mode")?;
 let body=match choice{
  "map"|"filter"|"flat-map"=>{
   // The intermediate collection is produced once, then consumed by
   // another source-qualified graph. It is not replaced by a prior result.
   let computed=match choice{"map"|"filter"=>json!({"op":choice,"value":domain,"itemName":item,"indexName":index,"body":first}),_=>json!({"op":"fold","value":domain,"initial":array(vec![]),"itemName":item,"indexName":index,"accumulatorName":acc,"body":{"op":"concat","args":[var(acc),first]}})};
   json!({"op":"let","bindings":[{"name":derived,"value":computed}],"body":second})
  },
  "element-chain"=>json!({"op":"map","value":domain,"itemName":item,"indexName":index,"body":{"op":"let","bindings":[{"name":derived,"value":first}],"body":second}}),
  "conditional-element-chain"=>{
   // Preserve the actual original occurrence for the second procedure.
   // An independently qualified first Boolean mechanism decides routing;
   // the second is evaluated only for accepted original occurrences.
   json!({"op":"fold","value":domain,"initial":array(vec![]),"itemName":item,"indexName":index,"accumulatorName":acc,
    "body":{"op":"if","condition":first,"then":{"op":"let","bindings":[{"name":derived,"value":var(item)}],"body":{"op":"concat","args":[var(acc),array(vec![second])]}},"else":var(acc)}})
  },
  _=>return Err("E_INTEGRITY: unrecognized higher-order native control choice".into())
 };
 let program=engineering::program(body,&functions);engineering::validate_owned_execution(&program)?;
 let receipt=json!({"schema":"asterion.control.derived-native-cross-family-higher-order-procedure/1","actualOriginalFirstQualifiedCapsule":b["first"],"actualOriginalSecondQualifiedCapsule":b["second"],"actualOriginalIndependentEvaluationLineagesDisjoint":true,"actualDistinctOriginalMechanismAndObjectiveFamilies":true,
   "actualFirstGuardedGraphAdapterDigest":engineering::digest("control.engineering.source",&first_program)?,"actualSecondGuardedGraphAdapterDigest":engineering::digest("control.engineering.source",&second_program)?,
   "actualFrozenNewControlAndDataflowChoice":mode,"actualFrozenDerivedIntermediateShape":b["actualIntermediateShape"],"actualCurrentOriginalCollectionRole":b["domainInputPath"],"actualFrozenContextAndDataflowBindings":selected,
   "actualNewTerminalOutputRole":output,"actualOriginalGuardedProgramsExecutedAtNewDynamicControlFlow":true,"actualComputedIntermediateNotHistoricalValues":true,"actualWholeIndependentTerminalQualificationStillRequired":true,"externalEffectsAuthorized":false});
 Ok(Some(json!({"sourceRoot":format!("acquired-higher-order-lift:{identity}"),"sourceLineage":roots,"sourceContentLineage":pins,"retainedSourceEvidence":support.into_values().collect::<Vec<_>>(),"program":program,"actualFrozenHigherOrderLift":receipt,"actualCurrentRolePreference":score})))
}
