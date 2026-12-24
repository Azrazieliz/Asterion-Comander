//! One original product objective may require disparate native mechanisms.
//! Decompose source sections, admit each through the existing generic original
//! engineering entrypoint and infer connections from actual observed typed
//! ports. No domain-specific dispatch list or pre-existing project is needed.
#[path="source_port_contract.rs"] pub(super) mod source_port_contract;
use super::{analysis,digest,program,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn item_name(s:&str)->bool{!s.is_empty()&&s.len()<=48&&s.bytes().next().is_some_and(|x|x.is_ascii_alphabetic())&&s.bytes().all(|x|x.is_ascii_alphanumeric()||x==b'_')}
fn ptr(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn v(name:&str)->Value{json!({"op":"var","name":name})}
fn g(base:Value,key:&str)->Value{json!({"op":"get","value":base,"path":format!("/{}",ptr(key))})}
fn rec(m:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":m})}
fn file(files:&mut Vec<Value>,name:&str,source:String){files.push(json!({"path":name,"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source}));}
fn boundary(text:&str)->bool{text.trim().to_ascii_lowercase().starts_with("component ")}
pub(super) fn probe(original:&str,root:&str,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let mut lines=original.lines();let Some(heading)=lines.next()else{return Ok(None)};let heading=heading.trim().trim_end_matches(['.','!']).to_ascii_lowercase();
 if !heading.starts_with("build an integrated ")&&!heading.starts_with("create an integrated "){return Ok(None);}
 let networked=heading.contains("networked android");let persistent=heading.contains("persistent");
 if persistent&&!networked{return Ok(None);}if !networked&&!heading.contains("product")&&!heading.contains("application"){return Ok(None);}
 let body=original.split_once('\n').map(|(_,body)|body).unwrap_or("");
 let named=body.lines().any(boundary);
 let components=if named{
 let mut sections=Vec::<(String,String)>::new();for line in lines{let line=line.trim();if line.is_empty(){continue;}
  if boundary(line){let Some((name,body))=line[10..].split_once(':')else{return Ok(None)};let name=name.trim().to_ascii_lowercase();if !item_name(&name)||sections.iter().any(|(x,_)|x==&name){return Ok(None);}sections.push((name,body.trim().to_owned()));}
  else if let Some((_,body))=sections.last_mut(){body.push('\n');body.push_str(line);}else{return Ok(None);}
 }
 if !(2..=8).contains(&sections.len()){return Ok(None);}
 let mut components=vec![];for (name,objective)in sections{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: integrated product admission".into());}
  // Prevent nested product recursion. Each component is an independent
  // admitted native objective, not another application assembly directive.
  if objective.to_ascii_lowercase().starts_with("build an integrated ")||objective.to_ascii_lowercase().starts_with("create an integrated "){return Ok(None);}
  let source=format!("component:{}",digest("control.integrated-product.component",&json!({"source":root,"name":name,"objective":objective}))?);
  let Some(admission)=super::probe_original_construction(&objective,&source,memory,cancel)?else{return Ok(None);};
  if admission["contract"]["complete"]!=true{return Ok(None);}
  components.push(json!({"name":name,"originalObjective":objective,"sourceRoot":source,"operation":admission["operation"],"contract":admission["contract"]}));
 }
 components
 }else{let Some(discovered)=super::product_decomposition::discover(body,root,memory,cancel)?else{return Ok(None);};discovered};
 let mut contract=json!({"schema":"asterion.control.integrated-product-contract/1","complete":true,"originalObjective":original,"sourceRoot":root,"components":components,"networkedAndroidRequested":networked,"architectureDirective":"infer complete source-observed component connections and shared inputs; no original wiring explicitly supplied","publicationAuthorized":false,"externalEffectsAuthorized":false});
 if !named{contract["featureBoundariesInferred"]=json!(true);contract["featureBodySourceOffset"]=json!(original.len()-body.len());}
 if persistent{contract["durableWorkspaceRequested"]=json!(true);}
 Ok(Some(contract))
}
fn strip_shape(s:&Value)->Value{match s["kind"].as_str(){
 Some("record")=>json!({"kind":"record","fields":s["fields"].as_object().into_iter().flatten().map(|(k,v)|(k.clone(),strip_shape(v))).collect::<BTreeMap<_,_>>(),"optional":s["optional"].as_bool().unwrap_or(false),"nullable":s["nullable"].as_bool().unwrap_or(false)}),
 Some("array")=>json!({"kind":"array","item":strip_shape(&s["item"]),"optional":s["optional"].as_bool().unwrap_or(false),"nullable":s["nullable"].as_bool().unwrap_or(false)}),
 _=>json!({"kind":s["kind"],"optional":s["optional"].as_bool().unwrap_or(false),"nullable":s["nullable"].as_bool().unwrap_or(false)})}}
fn observed(c:&Value)->Result<(bool,Vec<Value>,Value,Value),String>{
 let rows=c["prospectiveEvaluation"].as_array().ok_or("E_EVIDENCE: product component observations")?;let mut paths=BTreeSet::new();super::program_application::input_paths(&c["program"],&mut paths);
 let wrapped=paths.iter().filter(|p|!p.is_empty()).all(|p|p=="/problem"||p.starts_with("/problem/"))&&paths.iter().any(|p|!p.is_empty());
 let examples=rows.iter().filter(|r|r["matched"]==true).filter_map(|r|r.get("input")).map(|x|if wrapped&&x.get("problem").is_some(){x["problem"].clone()}else{x.clone()}).collect::<Vec<_>>();
 let outputs=rows.iter().filter(|r|r["matched"]==true).filter_map(|r|r.get("actual").or_else(||r.get("expected")).or_else(||r.get("fusedNativeExecution"))).collect::<Vec<_>>();
 if examples.len()<2||outputs.len()<2{return Err("E_EVIDENCE: insufficient source-bound component behaviors".into());}
 let declared=source_port_contract::qualify(c,&examples.iter().collect::<Vec<_>>(),&outputs)?;let mut input=if let Some((input,_))=&declared{input.clone()}else{super::program_application::shape(&examples.iter().collect::<Vec<_>>())?};
 let reads=super::program_application::source_read_projection(&c["program"]);let mut omitted=vec![];super::program_application::project_read_shape(&mut input,if wrapped{"/problem"}else{""},&reads,&mut omitted);
 if input["kind"]!="record"{return Err("E_TYPE: integrated product requires original record component inputs".into());}
 let output=if let Some((_,output))=declared{output}else{super::program_application::shape(&outputs)?};
 if output["kind"]!="record"{return Err("E_TYPE: integrated product requires named output ports".into());}
 Ok((wrapped,examples,strip_shape(&input),strip_shape(&output)))
}
fn construct_children(contract:&Value,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut children=vec![];
 for c in contract["components"].as_array().unwrap(){
  let mut child_grant=grant.clone();let held=resident_bytes(&json!(children))?.saturating_mul(2);let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20);
  let available=memory.checked_sub(held).filter(|m|*m>=8<<20).ok_or("E_RESOURCE: retaining independent product components")?;child_grant["memoryBytes"]=json!(available);
  let mut q=json!({"operation":c["operation"],"objective":c["originalObjective"],"sourceRoot":c["sourceRoot"],"grant":child_grant});
  let mut child=Value::Null;
  for _ in 0..128{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: integrated product component".into());}child=super::execute_cancelable(&q,cancel)?;
   if child["state"]!="suspended"{break;}if child["checkpoint"].is_null(){return Err("E_RESOURCE: integrated product child requires additional grant".into());}q["checkpoint"]=child["checkpoint"].clone();}
  if child["complete"]!=true||child["externalEffectsAuthorized"]!=false||child["publicationAuthorized"]!=false||child["contract"]!=c["contract"]||!child["program"].is_object(){return Err(format!("E_EVIDENCE: product component {} unresolved: {}",c["name"],child["state"]));}
  analysis::pure_closed(&child["program"])?;let mut item=child;item["componentName"]=c["name"].clone();children.push(item);
 }
 Ok(children)
}
pub(super) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let original=q["objective"].as_str().ok_or("E_TYPE: integrated product objective")?;let root=q["sourceRoot"].as_str().ok_or("E_TYPE: integrated product source")?;let mut grant=q["grant"].clone();let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20);
 let Some(contract)=probe(original,root,memory,cancel)?else{return Ok(json!({"state":"native-integrated-product-unresolved","complete":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));};
 let children=construct_children(&contract,&grant,cancel)?;let available=memory.checked_sub(resident_bytes(&json!(children))?.saturating_mul(2)).ok_or("E_RESOURCE: integrated component retention")?;grant["memoryBytes"]=json!(available);
 let obs=children.iter().map(observed).collect::<Result<Vec<_>,_>>()?;let names=children.iter().map(|c|c["componentName"].as_str().unwrap()).collect::<Vec<_>>();
 type Edge=(usize,String,Value,Value,super::semantic_port_projection::Projection);
 let mut edges=BTreeMap::<(usize,String),Edge>::new();let mut external=BTreeMap::<String,(Value,usize,String)>::new();let mut input_names=BTreeMap::<(usize,String),String>::new();
 for (i,(_,_,input,_))in obs.iter().enumerate(){for(k,target)in input["fields"].as_object().unwrap(){
  let mut matches=obs.iter().enumerate().filter(|(j,_)|*j!=i).filter_map(|(j,(_,_,_,out))|out["fields"].get(k).and_then(|source|super::semantic_port_projection::derive(source,target).map(|p|(j,k.clone(),source.clone(),p)))).collect::<Vec<_>>();
  // Same-name compatible outputs are stronger evidence. Otherwise a shared
  // same-name external input retains its source identity; rich structural
  // alias inference is admitted only if there is exactly one compatible source.
  let shared=obs.iter().enumerate().any(|(j,(_,_,other,_))|j!=i&&other["fields"].get(k)==Some(target));
  if matches.is_empty()&&!shared{
   for(j,(_,_,_,output))in obs.iter().enumerate(){if j==i{continue;}for(name,source)in output["fields"].as_object().unwrap(){
    if let Some(p)=super::semantic_port_projection::derive(source,target).filter(super::semantic_port_projection::distinctive){matches.push((j,name.clone(),source.clone(),p));}
   }}
  }
  if matches.len()>1{return Err(format!("E_COMPOSE: ambiguous product source port {}.{}",names[i],k));}
  if let Some((j,name,source,p))=matches.pop(){edges.insert((i,k.clone()),(j,name,source,target.clone(),p));continue;}
  let mut label=k.clone();if let Some((old,_,_))=external.get(&label){if old!=target{label=format!("{}_{}",names[i],k);}}
  if let Some((old,_,_))=external.get(&label){if old!=target{return Err("E_COMPOSE: external source name collision".into());}}else{external.insert(label.clone(),(target.clone(),i,k.clone()));}
  input_names.insert((i,k.clone()),label);
 }}
 if edges.is_empty(){return Err("E_COMPOSE: no source-grounded link between independent product components".into());}
 let mut remaining=(0..children.len()).collect::<BTreeSet<_>>();let mut order=vec![];while !remaining.is_empty(){
  let next=remaining.iter().find(|i|edges.iter().filter(|((to,_),_)|to==*i).all(|(_, (from,_,_,_,_))|order.contains(from))).copied().ok_or("E_COMPOSE: inferred product dependencies contain a cycle")?;remaining.remove(&next);order.push(next);}
 // Use the earliest topological owner as sample authority for a shared
 // external input. A consumer's native prospective records may otherwise
 // invalidate the producer before a live connection is actually observed.
 for (label,(_,owner,field)) in &mut external{
  if let Some((i,k))=order.iter().find_map(|i|input_names.iter().find(|((j,_),name)|i==j&&*name==label).map(|((j,k),_)|(*j,k.clone()))){*owner=i;*field=k;}
 }
 let mut functions=BTreeMap::new();let mut bindings=vec![];let mut outputs=BTreeMap::new();let mut link_rows=vec![];let mut public_inputs=BTreeMap::<String,Vec<String>>::new();
 for i in &order{let i=*i;let (mut linked,entry)=super::mechanism_linker::link(&children[i]["program"],names[i])?;
  for (k,v)in std::mem::take(&mut linked){if functions.insert(k,v).is_some(){return Err("E_COMPOSE: product function namespace collision".into());}}
  let mut fields=BTreeMap::new();for(k,_)in obs[i].2["fields"].as_object().unwrap(){
   let value=if let Some((from,source_name,source,target,projection))=edges.get(&(i,k.clone())){
    link_rows.push(json!({"from":names[*from],"output":source_name,"to":names[i],"input":k,"originalSourceShape":source,"destinationShape":target,"projectionPlan":projection.plan,"exactFieldAnchors":projection.exact,"semanticAliasFields":projection.aliased,"basis":if source_name==k{"exact source-observed port name and typed structural projection"}else{"unique rich source-observed interface shape with exact field anchors and explicit generic semantic role aliases"}}));super::semantic_port_projection::expression(&projection.plan,g(v(names[*from]),source_name),0)?}
   else{let label=&input_names[&(i,k.clone())];public_inputs.entry(label.clone()).or_default().push(format!("{}.{}",names[i],k));json!({"op":"input","path":format!("/problem/{}",ptr(label))})};
   fields.insert(k.clone(),value);
  }
  let logical=rec(fields);let input=if obs[i].0{rec(BTreeMap::from([("problem".into(),logical)]))}else{logical};bindings.push((names[i].to_owned(),json!({"op":"call","name":entry,"args":[input]})));outputs.insert(names[i].to_owned(),v(names[i]));
 }
 let body=bindings.into_iter().rev().fold(rec(outputs),|body,(name,value)|json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body}));let p=program(body,&functions);analysis::pure_closed(&p)?;
 let count=obs.iter().map(|x|x.1.len()).max().unwrap_or(0).min(12);let mut eval=vec![];let mut distinguishing=BTreeSet::<(usize,String)>::new();
 for case in 0..count{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: integrated product evaluation".into());}let mut input=BTreeMap::new();for(label,(_,i,k))in &external{input.insert(label.clone(),obs[*i].1[case%obs[*i].1.len()][k].clone());}
  let mut separate=BTreeMap::<String,Value>::new();for i in &order{let i=*i;let mut fields=BTreeMap::new();for(k,_)in obs[i].2["fields"].as_object().unwrap(){let value=if let Some((from,source_name,_,_,plan))=edges.get(&(i,k.clone())){let projection=super::semantic_port_projection::value(&plan.plan,&separate[names[*from]][source_name])?;if projection!=obs[i].1[case%obs[i].1.len()][k]&&projection.as_array().is_none_or(|a|!a.is_empty())&&!projection.is_null(){distinguishing.insert((i,k.clone()));}projection}else{input[&input_names[&(i,k.clone())]].clone()};fields.insert(k.clone(),value);}
   let input=if obs[i].0{json!({"problem":fields})}else{json!(fields)};let run=crate::cognition::continuation::run(&children[i]["program"],&input,&grant,cancel)?;if run["state"]!="completed"{return Err("E_EVIDENCE: separate source mechanism failed on composed input".into());}separate.insert(names[i].into(),run["result"].clone());}
  let input=json!({"problem":input});let expected=json!(separate);let got=crate::cognition::continuation::run(&p,&input,&grant,cancel)?;if got["state"]!="completed"||got["result"]!=expected{return Ok(json!({"state":"native-integrated-product-verification-unresolved","complete":false,"contract":contract,"witness":{"input":input,"expected":expected,"actual":got},"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
  eval.push(json!({"input":input,"actual":got["result"],"expected":expected,"matched":true,"independentlyAuthored":false}));
 }
 if distinguishing.len()!=edges.len(){return Err("E_EVIDENCE: not every inferred product link demonstrated a nonempty distinguishing actual source value".into());}
 let pin=digest("control.target-source-program",&p)?;let architecture=json!({"topologicalOrder":order.iter().map(|i|names[*i]).collect::<Vec<_>>(),"inferredEdges":link_rows,"externalInputs":public_inputs,"components":children.iter().map(|c|json!({"name":c["componentName"],"sourceRoot":c["sourceRoot"],"schema":c["schema"],"mechanismDigest":c["mechanismDigest"]})).collect::<Vec<_>>()});
 let mut files=vec![];for language in ["python","java","javascript"]{let emitted=super::source_backends::emit(&json!({"program":p,"language":language}))?;files.extend(emitted["generatedFiles"].as_array().unwrap().iter().cloned().map(|mut f|{f["language"]=json!(language);f}));}
 file(&mut files,"product-architecture.json",serde_json::to_string_pretty(&architecture).map_err(|e|e.to_string())?);
 let mut result=json!({"schema":"asterion.control.native-integrated-product/1","state":"native-integrated-product-source-proposed","originalObjective":original,"sourceRoot":root,"complete":true,"objectiveComplete":false,"contract":contract,"architecture":architecture,"program":p,"mechanismDigest":pin,"prospectiveEvaluation":eval,"generatedFiles":files,"actualNativeCompositionMatched":true,"independentComponentsConstructedFromOneObjective":true,"inferredSourcePortConnections":true,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 // Fused typed contracts retain each independent source port through
 // composition. Do not invent missing types in legacy sample-only shapes.
 let typed_input=source_port_contract::record(external.iter().map(|(name,(shape,_,_))|(name.clone(),shape.clone())).collect());
 let typed_output=source_port_contract::record(names.iter().enumerate().map(|(i,name)|((*name).to_owned(),obs[i].3.clone())).collect());
 if children.iter().any(|c|c["typedPorts"].is_object()||c["contract"]["typedPorts"].is_object())&&source_port_contract::valid_shape(&typed_input,0)&&source_port_contract::valid_shape(&typed_output,0){
  result["typedPorts"]=source_port_contract::contract(typed_input,typed_output);result["typedPorts"]["basis"]=json!("composed exact formal source ports and independently qualified legacy observed shapes");
  let rows=result["prospectiveEvaluation"].as_array().unwrap();let inputs=rows.iter().map(|r|&r["input"]["problem"]).collect::<Vec<_>>();let outputs=rows.iter().map(|r|&r["actual"]).collect::<Vec<_>>();
  source_port_contract::qualify(&result,&inputs,&outputs)?;
 }

 let incremental=match super::incremental_product::emit(&children,&result["architecture"],&pin,available,cancel){Ok(source)=>{
  result["incrementalPlan"]=source["plan"].clone();
  for f in source["generatedFiles"].as_array().unwrap(){let mut f=f.clone();f["path"]=json!(format!("incremental/{}",f["path"].as_str().unwrap()));result["generatedFiles"].as_array_mut().unwrap().push(f);}
  Some(source)
 },Err(reason)=>{result["incrementalCandidateUnresolved"]=json!(reason);None}};
 if contract["networkedAndroidRequested"]==true{
  let transfer=json!({"objective":"Turn the integrated project into a networked Android application.","sourceRoot":root,"projects":[{"label":"integrated project","candidate":result}],"grant":grant});
  let mut app=super::network_application::construct(&transfer,cancel)?;if app["complete"]!=true{return Err("E_SOURCE: product network application unresolved".into());}
  if let Some(source)=&incremental{
   for f in source["generatedFiles"].as_array().unwrap(){let mut f=f.clone();f["path"]=json!(format!("server/{}",f["path"].as_str().unwrap()));app["generatedFiles"].as_array_mut().unwrap().push(f);}
   app["incrementalPlan"]=source["plan"].clone();
  }
  if contract["durableWorkspaceRequested"]==true{super::product_workspace::augment(&result,&mut app,&grant,cancel)?;}
  result["networkApplication"]=json!({"applicationId":app["applicationId"],"interfacePlan":app["interfacePlan"],"serviceContract":app["serviceContract"],"mechanismDigest":app["mechanismDigest"]});
  if contract["durableWorkspaceRequested"]==true{result["networkApplication"]["workspaceContract"]=app["workspaceContract"].clone();result["durableTypedWorkspaceGenerated"]=json!(true);}
  if let Some(source)=&incremental{result["networkApplication"]["incrementalPlan"]=source["plan"].clone();}
  for f in app["generatedFiles"].as_array().unwrap(){let mut f=f.clone();f["path"]=json!(format!("product-app/{}",f["path"].as_str().unwrap()));result["generatedFiles"].as_array_mut().unwrap().push(f);}
 }
 if resident_bytes(&result)?.saturating_mul(2)>available{return Err("E_RESOURCE: integrated product source retention".into());}Ok(result)
}
