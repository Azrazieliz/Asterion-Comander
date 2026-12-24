//! Connect independently constructed native programs using typed original
//! observed ports. The adapter is derived from source records, not an
//! operation vocabulary for their application domains.
use super::{analysis,digest,program,resident_bytes};
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};
fn var(s:&str)->Value{json!({"op":"var","name":s})}
fn get(v:Value,p:&str)->Value{if p.is_empty(){v}else{json!({"op":"get","value":v,"path":p})}}
fn escape(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn unescape(s:&str)->String{s.replace("~1","/").replace("~0","~")}
fn words(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn paths(v:&Value,p:&str,out:&mut BTreeSet<String>){match v{Value::Object(map)=>{if !p.is_empty(){out.insert(p.into());}for(k,v)in map{paths(v,&format!("{p}/{}",escape(k)),out);}},_=>{out.insert(p.into());}}}
fn read_paths(v:&Value,out:&mut BTreeSet<String>){match v{Value::Object(m)=>{if v["op"]=="input"{out.insert(v["path"].as_str().unwrap_or("").into());}for x in m.values(){read_paths(x,out);}},Value::Array(a)=>for x in a{read_paths(x,out)},_=>{}}}
fn match_port(query:&str,values:&[Value],skip_problem:bool)->Option<String>{
 let first=values.first()?;let mut candidates=BTreeSet::new();paths(first,"",&mut candidates);let term=words(query);
 let matches=candidates.into_iter().filter(|p|{let a=words(p);let b=if skip_problem{words(p.strip_prefix("/problem/").unwrap_or(p))}else{a.clone()};(a==term||b==term)&&values.iter().all(|v|v.pointer(p).is_some())}).collect::<Vec<_>>();
 if let [path]=matches.as_slice(){Some(path.clone())}else{None}
}
fn samples(p:&Value)->Result<Vec<Value>,String>{
 let mut reads=BTreeSet::new();read_paths(&p["program"],&mut reads);
 let wrapped=reads.iter().filter(|r|!r.is_empty()).all(|r|r=="/problem"||r.starts_with("/problem/"))&&reads.iter().any(|r|!r.is_empty());
 let observed=p["prospectiveEvaluation"].as_array().ok_or("E_EVIDENCE: original project input samples")?;
 let v=observed.iter().filter_map(|r|r.get("input")).map(|v|if wrapped&&v.get("problem").is_none(){json!({"problem":v})}else{v.clone()}).collect::<Vec<_>>();
 if v.len()<2{return Err("E_EVIDENCE: original project requires multiple source inputs".into());}Ok(v)
}
fn outputs(p:&Value)->Vec<Value>{p["prospectiveEvaluation"].as_array().into_iter().flatten().filter_map(|r|r.get("actual").or_else(||r.get("expected")).or_else(||r.get("fusedNativeExecution"))).cloned().collect()}
fn signature(v:&Value)->Value{match v{Value::Object(m)=>json!(m.iter().map(|(k,v)|(k.clone(),signature(v))).collect::<BTreeMap<_,_>>()),Value::Array(a)=>{let set=a.iter().map(|v|signature(v).to_string()).collect::<BTreeSet<_>>();json!({"array":set})},Value::Number(n)=>json!(if n.as_i64().is_some(){"integer"}else{"number"}),Value::String(_)=>json!("string"),Value::Bool(_)=>json!("boolean"),_=>json!("null")}}
fn project<'a>(rows:&'a[Value],label:&str)->Option<&'a Value>{let label=label.trim().trim_start_matches("the ");let m=rows.iter().filter(|r|r["label"].as_str()==Some(label)||r["aliases"].as_array().is_some_and(|a|a.iter().any(|v|v.as_str()==Some(label)))).collect::<Vec<_>>();if let [r]=m.as_slice(){Some(&r["candidate"])}else{None}}
fn side(text:&str,suffix:&str)->Option<(String,String)>{
 let (reference,port)=text.split_once(" project's ").or_else(||text.split_once(" project’s "))?;
 let port=port.strip_suffix(suffix)?.trim();if port.is_empty(){return None;}
 Some((format!("{} project",reference.trim()),port.into()))
}
pub(super) fn probe(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{
 let lower=original.trim().trim_end_matches(['.','!']).to_lowercase();
 let Some(rest)=lower.strip_prefix("connect ").or_else(||lower.strip_prefix("link "))else{return Ok(None);};
 let Some((a,b))=rest.split_once(" to ")else{return Ok(None);};
 let Some((from,src))=side(a," output")else{return Ok(None);};let Some((to,dst))=side(b," input")else{return Ok(None);};
 let Some(rows)=projects.as_array()else{return Ok(None);};
 let (Some(a),Some(b))=(project(rows,&from),project(rows,&to))else{return Ok(None);};
 if a["sourceRoot"]==b["sourceRoot"]||[a,b].iter().any(|p|p["complete"]!=true||p["publicationAuthorized"]!=false||p["externalEffectsAuthorized"]!=false||!p["program"].is_object()){return Ok(None);}
 analysis::pure_closed(&a["program"])?;analysis::pure_closed(&b["program"])?;
 let av=outputs(a);let bv=samples(b)?;
 let (Some(from_path),Some(to_path))=(match_port(&src,&av,false),match_port(&dst,&bv,true))else{return Ok(None);};
 let signatures=av.iter().filter_map(|v|v.pointer(&from_path)).chain(bv.iter().filter_map(|v|v.pointer(&to_path))).map(|v|signature(v).to_string()).collect::<BTreeSet<_>>();
 if signatures.len()!=1||to_path.is_empty(){return Ok(None);}
 let mut reads=BTreeSet::new();read_paths(&b["program"],&mut reads);if !reads.iter().any(|p|p.is_empty()||p==&to_path||to_path.starts_with(&(p.clone()+"/"))||p.starts_with(&(to_path.clone()+"/"))){return Ok(None);}
 Ok(Some(json!({"schema":"asterion.control.project-dataflow-contract/1","complete":true,"originalObjective":original,"sourceRoot":root,"fromSource":a["sourceRoot"],"toSource":b["sourceRoot"],"fromProgram":digest("control.target-source-program",&a["program"])?,"toProgram":digest("control.target-source-program",&b["program"])?,"fromOutputPath":from_path,"toInputPath":to_path,"observedCompatibleValueShape":signatures.iter().next(),"originalPortConnectionDerived":true,"publicationAuthorized":false})))
}
fn replace_expr(base:Value,rows:&[&Value],keys:&[String],replacement:Value)->Result<Value,String>{
 if keys.is_empty(){return Ok(replacement);}
 let key=&keys[0];let schema=rows.first().and_then(|v|v.as_object()).ok_or("E_TYPE: destination path must traverse observed records")?;
 if rows.iter().any(|v|v.as_object().is_none_or(|m|m.keys().ne(schema.keys()))){return Err("E_TYPE: ambiguous destination record shape".into());}
 let mut fields=BTreeMap::new();for k in schema.keys(){let child=get(base.clone(),&format!("/{}",escape(k)));let expr=if k==key{let sub=rows.iter().map(|v|&v[k]).collect::<Vec<_>>();replace_expr(child,&sub,&keys[1..],replacement.clone())?}else{child};fields.insert(k.clone(),expr);}
 if !fields.contains_key(key){return Err("E_EVIDENCE: destination field absent".into());}
 Ok(json!({"op":"record","fields":fields}))
}
pub(super) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let original=q["objective"].as_str().ok_or("E_TYPE: project connection objective")?;let root=q["sourceRoot"].as_str().ok_or("E_TYPE: project connection source")?;
 let Some(contract)=probe(original,root,&q["projects"])?else{return Ok(json!({"state":"native-project-connection-unresolved","publicationAuthorized":false}));};
 let rows=q["projects"].as_array().unwrap();let find=|id:&Value|rows.iter().find(|r|r["candidate"]["sourceRoot"]==*id).map(|r|&r["candidate"]).ok_or("E_EVIDENCE: original source project");
 let a=find(&contract["fromSource"])?;let b=find(&contract["toSource"])?;
 let av=samples(a)?;let bv=samples(b)?;let source_path=contract["fromOutputPath"].as_str().unwrap();let target_path=contract["toInputPath"].as_str().unwrap();let keys=target_path.trim_start_matches('/').split('/').map(unescape).collect::<Vec<_>>();
 let (mut functions,aroot)=super::mechanism_linker::link(&a["program"],"dataflow-upstream")?;
 let (bf,broot)=super::mechanism_linker::link(&b["program"],"dataflow-downstream")?;
 for(k,v)in bf{if functions.insert(k,v).is_some(){return Err("E_COMPOSE: source function collision".into());}}
 let adapter=replace_expr(json!({"op":"input","path":"/problem/target"}),&bv.iter().collect::<Vec<_>>(),&keys,get(var("upstream"),source_path))?;
 let p=program(json!({"op":"let","bindings":[{"name":"upstream","value":{"op":"call","name":aroot,"args":[{"op":"input","path":"/problem/source"}]}}],"body":{"op":"let","bindings":[{"name":"downstream","value":{"op":"call","name":broot,"args":[adapter]}}],"body":{"op":"record","fields":{"upstream":var("upstream"),"downstream":var("downstream")}}}}),&functions);analysis::pure_closed(&p)?;
 let mut grant=q["grant"].clone();let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20).checked_sub(resident_bytes(q)?.saturating_mul(2)).ok_or("E_RESOURCE: project dataflow evidence")?;grant["memoryBytes"]=json!(memory);
 let mut evaluations=vec![];let mut seen=BTreeSet::new();let mut distinguishing=false;
 for i in 0..av.len().max(bv.len()){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native project connection".into());}
  let source=&av[i%av.len()];let original_target=&bv[(i+1)%bv.len()];let input=json!({"problem":{"source":source,"target":original_target}});
  if !seen.insert(input.to_string()){continue;}
  let x=crate::cognition::continuation::run(&a["program"],source,&grant,cancel)?;
  let mut patched=original_target.clone();let value=x["result"].pointer(source_path).ok_or("E_EVIDENCE: upstream actual output")?.clone();
  let slot=patched.pointer_mut(target_path).ok_or("E_EVIDENCE: downstream actual input")?;distinguishing|=*slot!=value;*slot=value;
  let y=crate::cognition::continuation::run(&b["program"],&patched,&grant,cancel)?;
  let z=crate::cognition::continuation::run(&p,&input,&grant,cancel)?;
  let expected=json!({"upstream":x["result"],"downstream":y["result"]});
  if [&x,&y,&z].iter().any(|v|v["state"]!="completed")||z["result"]!=expected{return Ok(json!({"state":"native-project-connection-verification-unresolved","publicationAuthorized":false,"contract":contract}));}
  evaluations.push(json!({"input":input,"expected":expected,"actual":z["result"],"matched":true,"independentlyAuthored":false}));
 }
 if !distinguishing||evaluations.len()<2{return Ok(json!({"state":"native-project-connection-coverage-unresolved","publicationAuthorized":false,"contract":contract}));}
 let pin=digest("control.project-dataflow.program",&p)?;let mut files=vec![];
 for target in ["java","python","javascript"]{let emission=super::source_backends::emit(&json!({"program":p,"language":target}))?;for f in emission["generatedFiles"].as_array().unwrap(){let mut f=f.clone();f["language"]=json!(target);files.push(f);}}
 Ok(json!({"schema":"asterion.control.native-project-dataflow/1","state":"native-source-project-dataflow-proposed","complete":true,"objectiveComplete":false,"originalObjective":original,"sourceRoot":root,"mechanismDigest":pin,"contract":contract,"program":p,"generatedFiles":files,"prospectiveEvaluation":evaluations,"actualNativeCompositionMatched":true,"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false}))
}
