//! Formulate a mixed native/connector task from the owner's original
//! objective instead of requiring a graph specification. Actual catalog
//! semantics chooses read capabilities, retained skill contracts expose
//! typed ports, and explicit natural-language dependencies bind results.
//! Missing or ambiguous values remain requirements, not invented inputs.
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;
use super::{accepts,compile,field,insert,parts,stop,integration,native_skill};
#[derive(Clone)]struct Port{path:String,shape:Value}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn words(s:&str)->Vec<String>{s.split(|c:char|!c.is_alphanumeric()&&c!='_'&&c!='-').filter(|v|!v.is_empty()).map(str::to_lowercase).filter(|v|!matches!(v.as_str(),"the"|"a"|"an"|"returned"|"result"|"output"|"input"|"field"|"port")).collect()}
fn leaf(path:&str)->String{parts(path).ok().and_then(|v|v.last().cloned()).unwrap_or_default()}
fn list_ports(shape:&Value,path:&str,out:&mut Vec<Port>,native:bool){
 let props=if native{shape["fields"].as_object()}else{shape["properties"].as_object()};
 if let Some(props)=props{for(k,v)in props{list_ports(v,&format!("{path}/{}",esc(k)),out,native);}return;}
 if shape["kind"]=="supplied-by-upstream"||path.is_empty(){return;}out.push(Port{path:path.into(),shape:shape.clone()});
}
fn ports(node:&Value,output:bool)->Vec<Port>{let mut out=vec![];if node["kind"]=="native"{list_ports(&node["capsule"]["body"][if output{"outputShape"}else{"externalInputShape"}],"",&mut out,true);}else if !output{list_ports(&node["descriptor"]["inputSchema"],"",&mut out,false);}out}
fn matches(phrase:&str,path:&str)->bool{
 if phrase.starts_with('/'){return phrase==path;}
 let p=parts(path).unwrap_or_default();let mut tokens=words(phrase);if tokens.is_empty(){return false;}
 let terminal=canon(&p.last().cloned().unwrap_or_default());let all=canon(&tokens.join(""));
 if all==terminal{return true;}
 if tokens.last().is_some_and(|x|matches!(x.as_str(),"value"|"values")){tokens.pop();if canon(&tokens.join(""))==terminal{return true;}}
 // Ordered source-port segments; omitted intermediate record containers
 // are harmless only when the indicated terminal and qualifiers are unique.
 let mut split=None;for offset in 0..tokens.len(){if canon(&tokens[offset..].join(""))==terminal{split=Some(offset);break;}}
 let Some(offset)=split else{return false;};let prefix=&tokens[..offset];let mut at=0usize;
 for segment in p.iter().take(p.len().saturating_sub(1)){if at<prefix.len()&&canon(segment)==canon(&prefix[at]){at+=1;}}
 at==prefix.len()
}
fn select(phrase:&str,ports:&[Port],all:bool)->Result<Vec<Port>,String>{let matches=ports.iter().filter(|v|matches(phrase,&v.path)).cloned().collect::<Vec<_>>();if matches.is_empty()||!all&&matches.len()!=1{return Err(format!("E_INPUT: named port {phrase:?} matches {} actual source ports",matches.len()));}Ok(matches)}
fn value(raw:&str)->Result<Value,String>{
 let raw=raw.trim().trim_end_matches(['.','!']);if let Ok(v)=serde_json::from_str::<Value>(raw){return Ok(v);}
 match raw.to_ascii_lowercase().as_str(){"zero"=>Ok(json!(0)),"empty"|"empty list"|"no items"=>Ok(json!([])),"empty record"|"empty object"=>Ok(json!({})),"yes"=>Ok(json!(true)),"no"=>Ok(json!(false)),_=>Err(format!("E_INPUT: unestablished original assignment value {raw:?}"))}
}
fn remove(v:&mut Value,path:&[String]){if let Some((head,tail))=path.split_first(){if tail.is_empty(){if let Some(m)=v.as_object_mut(){m.remove(head);}}else if let Some(child)=v.get_mut(head){remove(child,tail);}}}
fn assignment(node:&Value,inputs:&mut Value,text:&str,witnesses:&mut Vec<Value>)->Result<(),String>{
 for raw in text.split(" and "){let raw=raw.trim();if raw.is_empty(){continue;}let (all,raw)=raw.strip_prefix("all ").map(|v|(true,v)).unwrap_or((false,raw));
 let (target,value_text)=raw.split_once(" set to ").or_else(||raw.split_once(" = ")).or_else(||raw.split_once(" are ")).ok_or_else(||format!("E_INPUT: assignment {raw:?} needs an original value"))?;
 let value=value(value_text)?;for p in select(target,&ports(node,false),all)?{if !accepts(&value,&p.shape){return Err(format!("E_TYPE: supplied value does not fit port {}",p.path));}insert(inputs,&parts(&p.path)?,&value)?;witnesses.push(json!({"node":node["id"],"inputPath":p.path,"originalAssignment":raw,"value":value}));}
 }Ok(())
}
fn skill_for_clause<'a>(clause:&str,skills:&'a Value)->Result<Option<(&'a str,&'a Value)>,String>{
 let lower=clause.to_ascii_lowercase();let mut names=skills.as_object().into_iter().flat_map(|m|m.iter()).filter(|(name,_)|lower.match_indices(name.as_str()).any(|(i,_)|{
 let start=lower[..i].chars().next_back();let end=lower[i+name.len()..].chars().next();!start.is_some_and(|c|c.is_ascii_alphanumeric()||matches!(c,'-'|'_'))&&!end.is_some_and(|c|c.is_ascii_alphanumeric()||matches!(c,'-'|'_'))
 })).collect::<Vec<_>>();names.sort_by_key(|(name,_)|std::cmp::Reverse(name.len()));
 if names.len()>1&&names[0].0.len()==names[1].0.len(){return Err("E_INPUT: multiple retained native skills named in one objective clause".into());}
 Ok(names.first().map(|(name,c)|(name.as_str(),*c)))
}
fn read_for_clause(clause:&str,catalog:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<(Value,Value,Value)>,String>{
 let plan=integration::execute(&json!({"objective":clause,"catalog":catalog,"grant":grant}),cancel)?;
 let mut options=plan["options"].as_array().cloned().unwrap_or_default();options.retain(|v|matches!(v["access"].as_str(),Some("local-read"|"public-source-read")));
 options.sort_by(|a,b|b["score"].as_f64().unwrap_or(0.).total_cmp(&a["score"].as_f64().unwrap_or(0.)));
 let Some(best)=options.first()else{return Ok(None)};if options.get(1).is_some_and(|n|(best["score"].as_f64().unwrap_or(0.)-n["score"].as_f64().unwrap_or(0.)).abs()<0.1){return Ok(None);}
 let cap=field(best,"capability")?;let d=catalog["descriptors"].as_array().into_iter().flatten().find(|r|r["id"]==cap).ok_or("E_SCOPE: selected live read descriptor missing")?;
 Ok(Some((d.clone(),best["inputs"].clone(),best.clone())))
}
fn source_path(phrase:&str,producer:&Value)->Result<String,String>{
 if producer["kind"]=="native"{return Ok(select(phrase,&ports(producer,true),false)?.remove(0).path);}
 let v=phrase.trim();if v.starts_with('/'){parts(v)?;return Ok(v.into());}
 let mut tokens=words(v);if tokens.len()>1&&tokens.last().is_some_and(|x|matches!(x.as_str(),"value"|"values")){tokens.pop();}if tokens.len()!=1{return Err(format!("E_INPUT: exact original connector field name required for {v:?}"));}
 let key=v.split_whitespace().map(|x|x.trim_matches([',','.',':'])).find(|x|canon(x)==canon(&tokens[0])).unwrap_or(&tokens[0]);Ok(format!("/{}",esc(key)))
}
fn spec_clause(clause:&str)->(&str,Option<&str>,Option<&str>){
 let (base,binding)=clause.split_once(" using ").map(|(a,b)|(a,Some(b))).unwrap_or((clause,None));let (base,assign)=base.split_once(" with ").map(|(a,b)|(a,Some(b))).unwrap_or((base,None));(base.trim(),assign,binding)
}
pub(super) fn formulate(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 stop(cancel)?;let objective=field(q,"objective")?;let catalog=&q["catalog"];let skills=&q["skills"];
 let clauses=objective.split(" then ").flat_map(|s|s.split(';')).map(|s|s.trim().trim_end_matches(['.','!'])).filter(|s|!s.is_empty()).collect::<Vec<_>>();
 if clauses.len()<2||clauses.len()>16{return Ok(json!({"state":"workflow-objective-needs-sequenced-clauses","originalObjective":objective,"externalEffectsAuthorized":false}));}
 let mut nodes=Vec::<Value>::new();let mut links=Vec::new();let mut witnesses=Vec::new();let mut assignments=Vec::new();let mut missing=Vec::new();let mut unresolved=Vec::new();
 for (i,clause) in clauses.iter().enumerate(){stop(cancel)?;let (base,static_values,dependent)=spec_clause(clause);let id=format!("step{}",i+1);
 let (mut n,mut inputs,witness)=if let Some((name,cap))=skill_for_clause(base,skills)?{
  native_skill::validate_capsule(cap)?;(json!({"id":id,"kind":"native","capsule":cap,"after":if i>0{vec![format!("step{i}")]}else{vec![]}}),json!({}),json!({"clause":clause,"nativeSkillName":name,"capsuleDigest":cap["digest"],"selection":"retained-executable-skill-identity"}))
 }else{
  let Some((d,inputs,witness))=read_for_clause(base,catalog,&q["grant"],cancel)?else{unresolved.push(json!({"clause":clause,"reason":"no unique current read capability"}));continue;};
  (json!({"id":id,"kind":"read","capability":d["id"],"objective":base,"descriptor":d,"after":if i>0{vec![format!("step{i}")]}else{vec![]}}),inputs,json!({"clause":clause,"sourceCapabilitySelection":witness,"selection":"native-semantic-live-catalog"}))
 };
 if let Some(values)=static_values{if let Err(e)=assignment(&n,&mut inputs,values,&mut assignments){unresolved.push(json!({"clause":clause,"reason":e}));}}
 if let Some(binding)=dependent{
  if let Some((from,to))=binding.split_once(" as "){
   let producers=nodes.last().into_iter().collect::<Vec<_>>();if let [producer]=producers.as_slice(){match (source_path(from,producer),select(to,&ports(&n,false),false)){
    (Ok(path),Ok(mut p))=>{let target=p.remove(0);remove(&mut inputs,&parts(&target.path)?);links.push(json!({"fromNode":producer["id"],"fromPath":path,"toNode":id,"toPath":target.path}));assignments.push(json!({"node":id,"inputPath":target.path,"originalDependency":binding,"producerNode":producer["id"],"producerPath":path,"requiresActualObservation":producer["kind"]=="read"}));},
    (Err(e),_)|(_,Err(e))=>unresolved.push(json!({"clause":clause,"reason":e})),
   }}else{unresolved.push(json!({"clause":clause,"reason":"dependent clause has no preceding source"}));}
  }else{unresolved.push(json!({"clause":clause,"reason":"dependency must identify original result and its intended input"}));}
 }
 n["inputs"]=inputs;witnesses.push(witness);nodes.push(n);
 }
 for n in &nodes{let required=if n["kind"]=="read"{n["descriptor"]["inputSchema"]["required"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|p|format!("/{}",esc(p))).collect::<BTreeSet<_>>()}else{ports(n,false).into_iter().filter(|p|p.shape["optional"]!=true).map(|p|p.path).collect::<BTreeSet<_>>()};
 for p in required{if n["inputs"].pointer(&p).is_none()&&!links.iter().any(|e|e["toNode"]==n["id"]&&e["toPath"]==p){missing.push(json!({"node":n["id"],"inputPath":p,"originalSourceContract":if n["kind"]=="native"{n["capsule"]["digest"].clone()}else{n["descriptor"]["revision"].clone()}}));}}
 }
 let graph=json!({"nodes":nodes,"links":links});if !unresolved.is_empty()||!missing.is_empty(){return Ok(json!({"state":"workflow-objective-inputs-unresolved","originalObjective":objective,"partialGraph":graph,"unresolvedClauses":unresolved,"missingInputs":missing,"selectionWitnesses":witnesses,"bindingWitnesses":assignments,"noValuesInvented":true,"externalEffectsAuthorized":false}));}
 let result=compile(&json!({"objective":objective,"catalog":catalog,"nodes":graph["nodes"],"links":graph["links"],"grant":q["grant"]}),cancel)?;
 Ok(json!({"state":result["state"],"definition":result["definition"],"nativeObjectivePlan":{"originalObjective":objective,"nativeSelectedOperationCount":nodes.len(),"selectionWitnesses":witnesses,"bindingWitnesses":assignments,"graphNodeCount":nodes.len(),"graphLinkCount":links.len(),"sourceContractsUsed":true,"userSuppliedGraph":false,"noValuesInvented":true},"noConnectorExecuted":true,"externalEffectsAuthorized":false}))
}
