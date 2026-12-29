//! Public-input/derived-output structural composition. A component interface
//! can require one record assembled from several existing source results
//! and fields of the actual original public interface. Preserve exact
//! source identities and derive the ordinary executable adapter, never a
//! guessed field alias or a synthetic public parameter.
use super::*;
const PUBLIC:usize=u32::MAX as usize;
const DOMAIN:&str="control.original-graph-mixed-public-structural-binding";
fn input(path:&str)->Value{json!({"op":"input","path":path})}
fn rewritten(v:&Value)->Value{
 if v["op"]=="const"{return v.clone();}
 if v["op"]=="var"&&v["name"]==format!("graph_stage_{PUBLIC}"){return input("");}
 if v["op"]=="get"{let value=rewritten(&v["value"]);let path=v["path"].as_str().unwrap_or("");if value["op"]=="input"{return input(&format!("{}{path}",value["path"].as_str().unwrap_or("")));}return json!({"op":"get","value":value,"path":path});}
 match v{Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|(k.clone(),rewritten(x))).collect()),Value::Array(a)=>Value::Array(a.iter().map(rewritten).collect()),_=>v.clone()}
}
fn producer_contracts(selected:&Selection,dependencies:&BTreeSet<usize>)->Option<Value>{
 let rows=dependencies.iter().map(|i|{let m=selected.choices.get(*i)?.as_ref()?;Some(json!({"stage":i,"actualSourceMechanismIdentity":m.identity,"actualOriginalOutputShape":m.output}))}).collect::<Option<Vec<_>>>()?;Some(json!(rows))
}
pub(super) fn options(public:&Value,available:&[(usize,&Value)],selected:&Selection,i:usize,name:&str,shape:&Value,b:&mut Budget,c:&AtomicBool)->Result<Vec<Binding>,String>{
 if available.iter().any(|(i,_)|*i==PUBLIC){return Err("E_RESOURCE: native source architecture requires a larger public-origin identity representation".into());}let mut sources=available.to_vec();sources.push((PUBLIC,public));let mut alternatives=vec![];let mut seen=BTreeSet::new();
 for plan in structural_adapter::productive_alternatives(&sources,name,shape,PUBLIC,b,c)?{
  let mut dependencies=BTreeSet::new();structural_adapter::dependencies(&plan,&mut dependencies);
  if !dependencies.remove(&PUBLIC){continue;}
  if !structural_adapter::reopen(&plan,&sources,name,shape){return Err("E_INTEGRITY: derived mixed public structural plan failed exact source reopening".into());}
  let expression=rewritten(&structural_adapter::expression(&plan));if !seen.insert(expression.to_string()){continue;}
  if matches!(&plan,structural_adapter::Plan::Source{producer,path,conversion:structural_adapter::Convert::Identity}if *producer==PUBLIC&&path==&format!("/{}",esc(name))){alternatives.push(Binding::Public(name.to_owned()));continue;}
  let body=json!({"actualOriginalConsumerStage":i,"actualOriginalConsumerFormal":name,"actualOriginalConsumerShape":shape,"actualOriginalPublicInterface":public,"actualOriginalProducerContracts":producer_contracts(selected,&dependencies).ok_or("E_INTEGRITY: mixed public structural producer missing")?,"actualExactStructuralProjectionPlan":plan,"actualOriginalTypedProjectionEvidence":structural_adapter::report(&plan),"actualInventedStructuralAdapterExpression":expression,"actualOriginalProducerDependencies":dependencies,"actualOriginalPublicTypeImplicationEstablished":true,"actualOriginalWholeObjectiveMeaningEstablished":false});
  let pin=digest(DOMAIN,&body)?;alternatives.push(Binding::Invented{expression,dependencies,source:json!({"actualMixedPublicStructuralAdapterDigest":pin,"body":body})});
 }
 b.memory(&json!(alternatives.iter().map(binding_report).collect::<Vec<_>>()))?;Ok(alternatives)
}
pub(super) fn revalidate(binding:&Binding,public:&Value,available:&[(usize,&Value)],selected:&Selection,i:usize,name:&str,shape:&Value)->Result<bool,String>{
 let Binding::Invented{expression,dependencies,source}=binding else{return Ok(false);};if source.get("actualMixedPublicStructuralAdapterDigest").is_none(){return Ok(false);}
 let body=&source["body"];if source["actualMixedPublicStructuralAdapterDigest"]!=digest(DOMAIN,body)?||body["actualOriginalConsumerStage"]!=json!(i)||body["actualOriginalConsumerFormal"]!=name||body["actualOriginalConsumerShape"]!=*shape||body["actualOriginalPublicInterface"]!=*public||body["actualOriginalProducerDependencies"]!=json!(dependencies)||body["actualOriginalProducerContracts"]!=producer_contracts(selected,dependencies).ok_or("E_INTEGRITY: mixed native public source producer changed")?||body["actualInventedStructuralAdapterExpression"]!=*expression{return Err("E_INTEGRITY: mixed public structural adapter source authority changed".into());}
 let plan:structural_adapter::Plan=serde_json::from_value(body["actualExactStructuralProjectionPlan"].clone()).map_err(|_|"E_INTEGRITY: exact mixed public structural projection plan shape")?;
 let mut required=BTreeSet::new();structural_adapter::dependencies(&plan,&mut required);if !required.remove(&PUBLIC)||required!=*dependencies||rewritten(&structural_adapter::expression(&plan))!=*expression{return Err("E_INTEGRITY: mixed public structural adapter expression changed".into());}
 let mut sources=available.to_vec();sources.push((PUBLIC,public));if !structural_adapter::reopen(&plan,&sources,name,shape){return Err("E_INTEGRITY: mixed public structural adapter no longer follows original types".into());}
 Ok(true)
}
