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
 let p=parts(path).unwrap_or_default();let tokens=words(phrase);if tokens.is_empty(){return false;}
 let terminal=canon(&p.last().cloned().unwrap_or_default());
 let qualified=|tokens:&[String]|->bool{if canon(&tokens.join(""))==terminal{return true;}let Some(offset)=(0..tokens.len()).find(|&offset|canon(&tokens[offset..].join(""))==terminal)else{return false;};let prefix=&tokens[..offset];let mut at=0usize;for segment in p.iter().take(p.len().saturating_sub(1)){if at<prefix.len()&&canon(segment)==canon(&prefix[at]){at+=1;}}at==prefix.len()};
 // A genuine field may itself end in Value or Values. First preserve its full
 // identity and qualifiers; only then test an optional spoken unit suffix.
 qualified(&tokens)||tokens.last().is_some_and(|x|matches!(x.as_str(),"value"|"values"))&&qualified(&tokens[..tokens.len()-1])
}
fn select(phrase:&str,ports:&[Port],all:bool)->Result<Vec<Port>,String>{let matches=ports.iter().filter(|v|matches(phrase,&v.path)).cloned().collect::<Vec<_>>();if matches.is_empty()||!all&&matches.len()!=1{return Err(format!("E_INPUT: named port {phrase:?} matches {} actual source ports",matches.len()));}Ok(matches)}
fn value(raw:&str)->Result<Value,String>{
 let raw=raw.trim().trim_end_matches(['.','!']);if let Ok(v)=serde_json::from_str::<Value>(raw){return Ok(v);}
 match raw.to_ascii_lowercase().as_str(){"zero"=>Ok(json!(0)),"empty"|"empty list"|"no items"=>Ok(json!([])),"empty record"|"empty object"=>Ok(json!({})),"yes"=>Ok(json!(true)),"no"=>Ok(json!(false)),_=>Err(format!("E_INPUT: unestablished original assignment value {raw:?}"))}
}
fn remove(v:&mut Value,path:&[String]){if let Some((head,tail))=path.split_first(){if tail.is_empty(){if let Some(m)=v.as_object_mut(){m.remove(head);}}else if let Some(child)=v.get_mut(head){remove(child,tail);}}}
fn assignment(node:&Value,inputs:&mut Value,text:&str,witnesses:&mut Vec<Value>)->Result<(),String>{
 for raw in text.split(" and "){let raw=raw.trim();if raw.is_empty(){continue;}let (all,raw)=raw.strip_prefix("all ").map(|v|(true,v)).unwrap_or((false,raw));
 let (target,value_text)=split_ci(raw," set to ").or_else(||raw.split_once(" = ")).or_else(||split_ci(raw," are ")).ok_or_else(||format!("E_INPUT: assignment {raw:?} needs an original value"))?;
 let (value_text,exception)=split_ci(value_text," except ").map(|(a,b)|(a,Some(b))).unwrap_or((value_text,None));
 let value=value(value_text)?;let mut selected=select(target,&ports(node,false),all)?;
 if let Some(exception)=exception{let excluded=select(exception,&selected,false)?.remove(0);selected.retain(|p|p.path!=excluded.path);witnesses.push(json!({"node":node["id"],"leftUnfilledInputPath":excluded.path,"originalAssignment":raw,"reason":"explicit owner exception"}));}
 for p in selected{if !accepts(&value,&p.shape){return Err(format!("E_TYPE: supplied value does not fit port {}",p.path));}insert(inputs,&parts(&p.path)?,&value)?;witnesses.push(json!({"node":node["id"],"inputPath":p.path,"originalAssignment":raw,"value":value}));}
 }Ok(())
}
fn skill_for_clause<'a>(clause:&str,skills:&'a Value)->Result<Option<(&'a str,&'a Value,&'static str)>,String>{
 let lower=clause.to_ascii_lowercase();let mut names=skills.as_object().into_iter().flat_map(|m|m.iter()).filter(|(name,_)|lower.match_indices(name.as_str()).any(|(i,_)|{
 let start=lower[..i].chars().next_back();let end=lower[i+name.len()..].chars().next();!start.is_some_and(|c|c.is_ascii_alphanumeric()||matches!(c,'-'|'_'))&&!end.is_some_and(|c|c.is_ascii_alphanumeric()||matches!(c,'-'|'_'))
 })).collect::<Vec<_>>();names.sort_by_key(|(name,_)|std::cmp::Reverse(name.len()));
 if names.len()>1&&names[0].0.len()==names[1].0.len(){return Err("E_INPUT: multiple retained native skills named in one objective clause".into());}
 if let Some((name,c))=names.first(){return Ok(Some((name.as_str(),*c,"exact-retained-skill-name")));}
 // Source descriptions are original construction objectives, not an
 // installed hand-maintained mapping by feature. Only a clear unique
 // pure-computation match may choose a skill without its internal name.
 let query=words(clause).into_iter().filter(|v|v.len()>=3&&!matches!(v.as_str(),"calculate"|"compute"|"derive"|"evaluate"|"solve"|"apply"|"native"|"skill"|"please")).collect::<BTreeSet<_>>();
 if !["calculate","compute","derive","evaluate","solve","apply","use native"].iter().any(|v|lower.contains(v))||query.len()<2{return Ok(None);}
 let mut scored=Vec::new();for(name,cap)in skills.as_object().into_iter().flatten(){
  let mut terms=words(cap["body"]["originalObjective"].as_str().unwrap_or("")).into_iter().collect::<BTreeSet<_>>();
  for stage in cap["body"]["stages"].as_array().into_iter().flatten(){terms.extend(words(stage["sourceObjective"].as_str().unwrap_or("")));}
  let shared=query.intersection(&terms).cloned().collect::<Vec<_>>();if shared.len()>=2{scored.push((name,cap,shared.len()as f64/query.len()as f64));}
 }scored.sort_by(|a,b|b.2.total_cmp(&a.2));
 let Some((name,cap,score))=scored.first()else{return Ok(None);};if *score<0.5||scored.get(1).is_some_and(|v|(score-v.2).abs()<0.18){return Ok(None);}
 Ok(Some((name.as_str(),*cap,"unique-original-source-objective-match")))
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
fn split_ci<'a>(s:&'a str,needle:&str)->Option<(&'a str,&'a str)>{let at=s.to_ascii_lowercase().find(needle)?;Some((&s[..at],&s[at+needle.len()..]))}
fn clauses(objective:&str)->Vec<&str>{
 let mut out=Vec::new();let mut remaining=objective;
 loop{let lower=remaining.to_ascii_lowercase();let next=[" and then "," then "," followed by "," after that ",". finally ",";"," finally "].iter().filter_map(|needle|lower.find(needle).map(|i|(i,needle.len()))).min_by_key(|x|x.0);
  let (one,rest)=if let Some((i,n))=next{(&remaining[..i],Some(&remaining[i+n..]))}else{(remaining,None)};
  let mut one=one.trim().trim_end_matches(['.','!']);for prefix in ["first, ","first ","then, ","then ","after that, ","after that ","next, ","next ","finally, ","finally "]{if one.to_ascii_lowercase().starts_with(prefix){one=&one[prefix.len()..];break;}}
  if !one.is_empty(){out.push(one);}if let Some(next)=rest{remaining=next;}else{break;}
 }out
}
fn spec_clause(clause:&str)->(&str,Option<&str>,Option<&str>){
 let (base,binding)=split_ci(clause," using ").map(|(a,b)|(a,Some(b))).unwrap_or((clause,None));let (base,assign)=split_ci(base," with ").map(|(a,b)|(a,Some(b))).unwrap_or((base,None));(base.trim(),assign,binding)
}
fn implicit_target(source_path:&str,producer:&Value,consumer:&Value,inputs:&Value)->Result<Port,String>{
 let missing=ports(consumer,false).into_iter().filter(|p|inputs.pointer(&p.path).is_none()).collect::<Vec<_>>();
 let named=missing.iter().filter(|p|canon(&leaf(&p.path))==canon(&leaf(source_path))).cloned().collect::<Vec<_>>();
 if named.len()==1{return Ok(named[0].clone());}
 if named.len()>1{return Err("E_INPUT: multiple unfilled ports have the returned field identity".into());}
 let compatible=if producer["kind"]=="native"{
  let source=ports(producer,true).into_iter().find(|p|p.path==source_path).ok_or("E_TYPE: actual native result port not found")?;
  let kind=source.shape["kind"].as_str().unwrap_or("");missing.into_iter().filter(|p|p.shape["kind"].as_str().or_else(||p.shape["type"].as_str())==Some(kind)||kind=="integer"&&p.shape["type"]=="number").collect::<Vec<_>>()
 }else{missing};
 if compatible.len()==1{Ok(compatible[0].clone())}else{Err(format!("E_INPUT: returned result has {} compatible unfilled target ports; exact consumer intent is unresolved",compatible.len()))}
}
/// Formulate an actual data-dependent operation choice from a natural
/// conditional objective. Both alternatives are selected from the current
/// read catalog, but only the runtime predicate can choose one.
fn formulate_conditional_goal(q:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let objective=field(q,"objective")?;let Some((source_clause,rest))=split_ci(objective," then if ")else{return Ok(None);};
 let Some((condition,branches))=rest.split_once(',').or_else(||split_ci(rest," then "))else{return Ok(Some(json!({"state":"workflow-objective-inputs-unresolved","originalObjective":objective,"unresolvedClauses":[{"reason":"conditional objective requires both original predicate and read alternatives"}],"externalEffectsAuthorized":false})))};
 let Some((yes,no))=split_ci(branches," otherwise ")else{return Ok(Some(json!({"state":"workflow-objective-inputs-unresolved","originalObjective":objective,"unresolvedClauses":[{"reason":"conditional objective needs an explicit alternative"}],"externalEffectsAuthorized":false})))};
 let mut comparison=None;for (phrase,op) in [(" is at least ","ge"),(" is at most ","le"),(" is greater than ","gt"),(" exceeds ","gt"),(" is above ","gt"),(" is less than ","lt"),(" is below ","lt"),(" equals ","eq"),(" is equal to ","eq"),(" is not equal to ","ne")]{
  if let Some((path,value_text))=split_ci(condition,phrase){comparison=Some((path,op,value(value_text)?));break;}
 }
 let Some((path,operator,literal))=comparison else{return Ok(Some(json!({"state":"workflow-objective-inputs-unresolved","originalObjective":objective,"unresolvedClauses":[{"reason":"original conditional comparison not established"}],"externalEffectsAuthorized":false})))};
 let mut selected=Vec::new();for clause in [source_clause,yes,no]{let Some((d,inputs,witness))=read_for_clause(clause.trim(),&q["catalog"],&q["grant"],cancel)?else{return Ok(Some(json!({"state":"workflow-objective-inputs-unresolved","originalObjective":objective,"unresolvedClauses":[{"clause":clause,"reason":"no unique current read capability"}],"externalEffectsAuthorized":false})))};
  for required in d["inputSchema"]["required"].as_array().into_iter().flatten().filter_map(Value::as_str){if inputs.get(required).is_none(){return Ok(Some(json!({"state":"workflow-objective-inputs-unresolved","originalObjective":objective,"missingInputs":[{"clause":clause,"inputPath":format!("/{}",esc(required))}],"externalEffectsAuthorized":false})));}}
  selected.push((d,inputs,witness));
 }
 let source=json!({"id":"observe","kind":"read","capability":selected[0].0["id"],"descriptor":selected[0].0,"inputs":selected[0].1});
 let source_path=source_path(path,&source)?;
 let condition=json!({"sourceNode":"observe","sourcePath":source_path,"operator":operator,"value":literal});
 let choice=json!({"id":"decision","kind":"conditional-read","condition":condition,"after":["observe"],"inputs":{},"branches":{
  "then":{"capability":selected[1].0["id"],"inputs":selected[1].1},"otherwise":{"capability":selected[2].0["id"],"inputs":selected[2].1}}});
 let result=compile(&json!({"objective":objective,"catalog":q["catalog"],"nodes":[source,choice],"links":[],"grant":q["grant"]}),cancel)?;
 Ok(Some(json!({"state":result["state"],"definition":result["definition"],"nativeObjectivePlan":{"originalObjective":objective,"goalDecomposition":"actual source observation and runtime-dependent authorized read choice","condition":condition,"selectionWitnesses":selected.into_iter().map(|(_,_,w)|w).collect::<Vec<_>>(),"graphNodeCount":2,"graphLinkCount":0,"userSuppliedGraph":false,"noValuesInvented":true},"noConnectorExecuted":true,"externalEffectsAuthorized":false})))
}
fn report_intent(text:&str)->bool{let lower=text.to_ascii_lowercase();["create a report","write a report","generate a report","make a report","create a document","generate a document","produce a report","prepare a report","create a spreadsheet","make a spreadsheet","create a workbook","create a presentation","create a slide deck","generate a presentation"].iter().any(|v|lower.starts_with(v))}
/// A high-level report goal itself establishes independent source acquisition
/// tasks and a terminal artifact objective. The owner need not enumerate
/// either a graph or a sequence of service calls.
fn formulate_report_goal(q:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let objective=field(q,"objective")?;if !report_intent(objective)||clauses(objective).len()!=1{return Ok(None);}
 let lower=objective.to_ascii_lowercase();let subjects=[" comparing "," about "," on "," covering "].iter().filter_map(|needle|lower.find(needle).map(|i|&objective[i+needle.len()..])).next();
 let Some(subjects)=subjects else{return Ok(None);};let subjects=subjects.split(" and ").map(str::trim).filter(|s|!s.is_empty()).collect::<Vec<_>>();if subjects.is_empty()||subjects.len()>8{return Ok(None);}
 let mut nodes=Vec::new();let mut witnesses=Vec::new();let mut missing=Vec::new();let mut unresolved=Vec::new();let mut identities=BTreeSet::new();
 for (i,subject) in subjects.iter().enumerate(){stop(cancel)?;let clause=format!("Observe {subject}");let Some((d,inputs,witness))=read_for_clause(&clause,&q["catalog"],&q["grant"],cancel)?else{unresolved.push(json!({"clause":subject,"reason":"no unique current evidence source for report subject"}));continue;};
  let cap=field(&d,"id")?;if !identities.insert(cap.to_owned()){unresolved.push(json!({"clause":subject,"reason":"multiple report subjects select the same ambiguous source"}));continue;}
  let node=format!("evidence{}",i+1);for required in d["inputSchema"]["required"].as_array().into_iter().flatten().filter_map(Value::as_str){if inputs.get(required).is_none(){missing.push(json!({"node":node,"inputPath":format!("/{}",esc(required)),"originalSourceContract":d["revision"]}));}}
  nodes.push(json!({"id":node,"kind":"read","capability":cap,"descriptor":d,"objective":subject,"inputs":inputs,"after":[]}));witnesses.push(json!({"originalReportSubject":subject,"sourceCapabilitySelection":witness,"selection":"native-semantic-live-catalog"}));
 }
 if !nodes.is_empty(){let deps=nodes.iter().map(|n|n["id"].clone()).collect::<Vec<_>>();nodes.push(json!({"id":"report","kind":"report","objective":objective,"sourceNodes":deps,"after":deps,"inputs":{}}));}
 let graph=json!({"nodes":nodes,"links":[]});if !unresolved.is_empty()||!missing.is_empty(){return Ok(Some(json!({"state":"workflow-objective-inputs-unresolved","originalObjective":objective,"partialGraph":graph,"unresolvedClauses":unresolved,"missingInputs":missing,"selectionWitnesses":witnesses,"bindingWitnesses":[],"noValuesInvented":true,"externalEffectsAuthorized":false})));}
 let result=compile(&json!({"objective":objective,"catalog":q["catalog"],"nodes":nodes,"links":[],"grant":q["grant"]}),cancel)?;
 Ok(Some(json!({"state":result["state"],"definition":result["definition"],"nativeObjectivePlan":{"originalObjective":objective,"goalDecomposition":"independent actual evidence acquisition plus terminal native document production","selectionWitnesses":witnesses,"bindingWitnesses":[],"graphNodeCount":nodes.len(),"graphLinkCount":0,"sourceContractsUsed":true,"userSuppliedGraph":false,"noValuesInvented":true},"noConnectorExecuted":true,"externalEffectsAuthorized":false})))
}
/// Research source selection remains an actual live descriptor decision. URLs
/// are original objective arguments, never synthesized destinations.
fn formulate_research_goal(q:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let objective=field(q,"objective")?;let lower=objective.to_ascii_lowercase();let urls=objective.split_whitespace().map(|s|s.trim_matches(['"','\'','(',')','[',']','<','>']).trim_end_matches([',',';','.','!','?'])).filter(|s|s.starts_with("https://")).collect::<BTreeSet<_>>();
 if urls.len()<2||!["compare","research","contradiction","agreement","conflict"].iter().any(|w|lower.contains(w)){return Ok(None);}
 let Some((descriptor,inputs,witness))=read_for_clause(objective,&q["catalog"],&q["grant"],cancel)?else{return Ok(None);};if descriptor["id"]!="crawler.research"||inputs["urls"].as_array().is_none_or(|v|v.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>()!=urls){return Ok(None);}
 let mut nodes=vec![json!({"id":"sources","kind":"read","capability":descriptor["id"],"inputs":inputs,"after":[]}),json!({"id":"analysis","kind":"research-analysis","objective":objective,"sourceNodes":["sources"],"inputs":{},"after":["sources"]})];
 if ["report","document","brief"].iter().any(|word|lower.contains(word)){nodes.push(json!({"id":"report","kind":"report","objective":objective,"sourceNodes":["sources"],"analysisNodes":["analysis"],"inputs":{},"after":["sources","analysis"]}));}
 let result=compile(&json!({"objective":objective,"catalog":q["catalog"],"nodes":nodes,"links":[],"grant":q["grant"]}),cancel)?;
 Ok(Some(json!({"state":result["state"],"definition":result["definition"],"nativeObjectivePlan":{"originalObjective":objective,"goalDecomposition":"explicit original public source acquisition, native attributed comparative reasoning and optional editable document production","selectionWitnesses":[witness],"graphNodeCount":nodes.len(),"graphLinkCount":0,"userSuppliedGraph":false,"noValuesInvented":true},"noConnectorExecuted":true,"externalEffectsAuthorized":false})))
}
/// A collection quantifier makes graph cardinality depend on the actual
/// previous output. Fixed source arguments and a native typed per-item port
/// are derived with the same existing symbolic objective binding mechanism.
fn formulate_foreach_goal(q:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let objective=field(q,"objective")?;let stages=clauses(objective);if !(2..=3).contains(&stages.len()){return Ok(None);}let Some(rest)=stages[1].strip_prefix("for each returned item ").or_else(||stages[1].strip_prefix("for every returned item ")).or_else(||stages[1].strip_prefix("for all returned items "))else{return Ok(None);};
 let(collection_path,operation)=if let Some(rest)=rest.strip_prefix("in "){let(collection,operation)=rest.split_once(' ').ok_or("E_INPUT: original collection source field and operation")?;let path=if collection.starts_with('/') {parts(collection)?;collection.to_owned()}else{format!("/{}",esc(collection))};(json!(path),operation)}else{(Value::Null,rest)};
 let(operation,maximum)=if let Some((operation,limit))=split_ci(operation," for up to "){let maximum=limit.trim_end_matches(" items").trim().parse::<u64>().map_err(|_|"E_INPUT: explicit collection execution maximum")?;if maximum==0{return Err("E_SCOPE: admitted collection execution extent".into());}(operation,json!(maximum))}else{(operation,Value::Null)};
 let(base,assign,binding)=spec_clause(operation);let Some((name,capsule,skill_witness))=skill_for_clause(base,&q["skills"])?else{return Ok(None);};native_skill::validate_capsule(capsule)?;
 let Some((descriptor,read_inputs,witness))=read_for_clause(stages[0],&q["catalog"],&q["grant"],cancel)?else{return Ok(None);};let native=json!({"id":"map","kind":"native","capsule":capsule});let mut inputs=json!({});let mut witnesses=Vec::new();if let Some(assign)=assign{assignment(&native,&mut inputs,assign,&mut witnesses)?;}
 let original=binding.ok_or("E_INPUT: original collection item port binding")?;let(from,to)=split_ci(original," as ").map(|(a,b)|(a,Some(b))).unwrap_or((original,None));let from=from.trim().strip_prefix("item ").ok_or("E_INPUT: actual current item source field")?;let target=if let Some(to)=to{select(to,&ports(&native,false),false)?.remove(0)}else{let missing=ports(&native,false).into_iter().filter(|p|inputs.pointer(&p.path).is_none()&&p.shape["optional"]!=true).collect::<Vec<_>>();let named=missing.iter().filter(|p|canon(&leaf(&p.path))==canon(from)).cloned().collect::<Vec<_>>();if named.len()==1{named[0].clone()}else if missing.len()==1{missing[0].clone()}else{return Err("E_INPUT: item value has no unique unfilled native consumer; original target clarification required".into());}};let item_binding=if from.starts_with('/') {parts(from)?;json!({"fromPath":from,"toPath":target.path})}else if collection_path.is_string()&&from.split_whitespace().count()==1{json!({"fromPath":format!("/{}",esc(from)),"toPath":target.path})}else{json!({"fieldMeaning":from,"toPath":target.path})};remove(&mut inputs,&parts(&target.path)?);
 for required in ports(&native,false).into_iter().filter(|v|v.shape["optional"]!=true){if required.path!=target.path&&inputs.pointer(&required.path).is_none(){return Err(format!("E_INPUT: missing original collection computation input {}",required.path));}}
 let mut nodes=vec![json!({"id":"observe","kind":"read","capability":descriptor["id"],"inputs":read_inputs,"after":[]}),json!({"id":"map","kind":"foreach","capsule":capsule,"sourceNode":"observe","collectionPath":collection_path,"maximumItems":maximum,"itemBindings":[item_binding],"inputs":inputs,"after":["observe"]})];let mut links=Vec::new();
 if stages.len()==3{let(base,assign,binding)=spec_clause(stages[2]);let Some((reducer,reducecap,selection))=skill_for_clause(base,&q["skills"])?else{return Ok(None);};native_skill::validate_capsule(reducecap)?;let reduce=json!({"id":"reduce","kind":"native","capsule":reducecap});let mut reduce_inputs=json!({});if let Some(assign)=assign{assignment(&reduce,&mut reduce_inputs,assign,&mut witnesses)?;}
  let original=binding.ok_or("E_INPUT: reducer needs original mapped result field binding")?;let(source,target)=split_ci(original," as ").ok_or("E_INPUT: reducer requires exact typed collection target")?;let source=source.trim().strip_prefix("all item results ").ok_or("E_INPUT: reduced input must identify all mapped item results")?;let source=select(source,&ports(&native,true),false)?.remove(0);let target=select(target,&ports(&reduce,false),false)?.remove(0);if target.shape["kind"]!="array"||target.shape["item"]["kind"]!=source.shape["kind"]{return Err("E_TYPE: mapped output item and native reducer array input differ".into());}remove(&mut reduce_inputs,&parts(&target.path)?);
  for required in ports(&reduce,false).into_iter().filter(|v|v.shape["optional"]!=true){if required.path!=target.path&&reduce_inputs.pointer(&required.path).is_none(){return Err(format!("E_INPUT: missing original reducer input {}",required.path));}}
  nodes[1]["resultProjections"]=json!([{"name":"reduction-input","path":source.path}]);nodes.push(json!({"id":"reduce","kind":"native","capsule":reducecap,"inputs":reduce_inputs,"after":["map"]}));links.push(json!({"fromNode":"map","fromPath":"/projections/reduction-input","toNode":"reduce","toPath":target.path}));witnesses.push(json!({"originalReduceBinding":original,"sourceProjection":source.path,"reducerName":reducer,"reducerSelection":selection,"typedArrayTarget":target.path}));
 }
 let compiled=compile(&json!({"objective":objective,"catalog":q["catalog"],"nodes":nodes,"links":links,"grant":q["grant"]}),cancel)?;
 Ok(Some(json!({"state":compiled["state"],"definition":compiled["definition"],"nativeObjectivePlan":{"originalObjective":objective,"goalDecomposition":"actual output collection drives independent source computation for every admitted item","selectionWitnesses":[witness,json!({"skillName":name,"selection":skill_witness,"originalQuantifier":stages[1],"maximumItems":maximum,"collectionPath":collection_path,"itemMeaning":from,"nativePort":target.path})],"bindingWitnesses":witnesses,"graphNodeCount":nodes.len(),"graphLinkCount":links.len(),"userSuppliedGraph":false,"noValuesInvented":true},"noConnectorExecuted":true,"externalEffectsAuthorized":false})))
}
/// A reviewed action proposal never executes a signed partner. The exact
/// original payload template and its evidence references are preserved;
/// later activation requires separate owner payload approval and review.
fn formulate_reviewed_draft(q:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let objective=field(q,"objective")?;let stages=clauses(objective);if stages.len()!=2{return Ok(None);}let Some(rest)=stages[1].strip_prefix("prepare a reviewed action draft for ").or_else(||stages[1].strip_prefix("draft a reviewed action for "))else{return Ok(None);};let(target,raw)=split_ci(rest," with payload ").ok_or("E_INPUT: exact original owner payload template required")?;let template:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original payload template must be an object with optional observed field references")?;
 let Some((source,inputs,source_witness))=read_for_clause(stages[0],&q["catalog"],&q["grant"],cancel)?else{return Ok(None);};
 let planned=integration::execute(&json!({"objective":format!("{target} with payload {raw}"),"catalog":q["catalog"],"grant":q["grant"]}),cancel)?;let mut candidates=planned["options"].as_array().cloned().unwrap_or_default();candidates.retain(|v|v["access"]=="reviewed-action");candidates.sort_by(|a,b|b["score"].as_f64().unwrap_or(0.).total_cmp(&a["score"].as_f64().unwrap_or(0.)));
 let Some(action)=candidates.first()else{return Ok(None);};if candidates.get(1).is_some_and(|v|(v["score"].as_f64().unwrap_or(0.)-action["score"].as_f64().unwrap_or(0.)).abs()<0.1){return Ok(None);}
 let nodes=json!([{"id":"observe","kind":"read","capability":source["id"],"inputs":inputs,"after":[]},{"id":"draft","kind":"reviewed-proposal","capability":action["capability"],"objective":objective,"payloadTemplate":template,"inputs":{},"after":["observe"]}]);
 let result=compile(&json!({"objective":objective,"catalog":q["catalog"],"nodes":nodes,"links":[],"grant":q["grant"]}),cancel)?;
 Ok(Some(json!({"state":result["state"],"definition":result["definition"],"nativeObjectivePlan":{"originalObjective":objective,"goalDecomposition":"actual evidence acquisition plus signer-bound review-only action draft from original payload template","selectionWitnesses":[source_witness,action],"graphNodeCount":2,"graphLinkCount":0,"userSuppliedGraph":false,"noValuesInvented":true,"ownerPayloadApprovalRequired":true,"separateSingleUseActionReviewRequired":true},"noConnectorExecuted":true,"externalEffectsAuthorized":false})))
}
pub(super) fn formulate(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 stop(cancel)?;let objective=field(q,"objective")?;let catalog=&q["catalog"];let skills=&q["skills"];
 if let Some(review)=formulate_reviewed_draft(q,cancel)?{return Ok(review);}
 if let Some(conditional)=formulate_conditional_goal(q,cancel)?{return Ok(conditional);}
 if let Some(foreach)=formulate_foreach_goal(q,cancel)?{return Ok(foreach);}
 if let Some(research)=formulate_research_goal(q,cancel)?{return Ok(research);}
 if let Some(report)=formulate_report_goal(q,cancel)?{return Ok(report);}
 let clauses=clauses(objective);
 if clauses.len()<2||clauses.len()>16{return Ok(json!({"state":"workflow-objective-needs-sequenced-clauses","originalObjective":objective,"externalEffectsAuthorized":false}));}
 let mut nodes=Vec::<Value>::new();let mut links=Vec::new();let mut witnesses=Vec::new();let mut assignments=Vec::new();let mut missing=Vec::new();let mut unresolved=Vec::new();
 for (i,clause) in clauses.iter().enumerate(){stop(cancel)?;let (base,static_values,dependent)=spec_clause(clause);let id=format!("step{}",i+1);
 if report_intent(base){let sources=nodes.iter().filter(|n|n["kind"]=="read").map(|n|n["id"].clone()).collect::<Vec<_>>();if sources.is_empty(){unresolved.push(json!({"clause":clause,"reason":"document objective has no actual read source dependency"}));continue;}
  let deps=nodes.iter().map(|n|n["id"].clone()).collect::<Vec<_>>();nodes.push(json!({"id":id,"kind":"report","objective":base,"sourceNodes":sources,"after":deps,"inputs":{}}));witnesses.push(json!({"clause":clause,"selection":"native document objective from actual preceding sources"}));continue;
 }
 let (mut n,mut inputs,witness)=if let Some((name,cap,selection))=skill_for_clause(base,skills)?{
  native_skill::validate_capsule(cap)?;(json!({"id":id,"kind":"native","capsule":cap,"after":if i>0{vec![format!("step{i}")]}else{vec![]}}),json!({}),json!({"clause":clause,"nativeSkillName":name,"capsuleDigest":cap["digest"],"selection":selection}))
 }else{
  let Some((d,inputs,witness))=read_for_clause(base,catalog,&q["grant"],cancel)?else{unresolved.push(json!({"clause":clause,"reason":"no unique current read capability"}));continue;};
  (json!({"id":id,"kind":"read","capability":d["id"],"objective":base,"descriptor":d,"after":if i>0{vec![format!("step{i}")]}else{vec![]}}),inputs,json!({"clause":clause,"sourceCapabilitySelection":witness,"selection":"native-semantic-live-catalog"}))
 };
 if let Some(values)=static_values{if let Err(e)=assignment(&n,&mut inputs,values,&mut assignments){unresolved.push(json!({"clause":clause,"reason":e}));}}
 if let Some(binding)=dependent{
  let (from,to)=split_ci(binding," as ").map(|(a,b)|(a,Some(b))).unwrap_or((binding,None));
  if let Some(producer)=nodes.last(){
   let resolution=source_path(from,producer).and_then(|path|{
    let target=if let Some(to)=to{select(to,&ports(&n,false),false)?.remove(0)}else{implicit_target(&path,producer,&n,&inputs)?};
    Ok((path,target))
   });
   match resolution{Ok((path,target))=>{remove(&mut inputs,&parts(&target.path)?);links.push(json!({"fromNode":producer["id"],"fromPath":path,"toNode":id,"toPath":target.path}));assignments.push(json!({"node":id,"inputPath":target.path,"originalDependency":binding,"producerNode":producer["id"],"producerPath":path,"requiresActualObservation":producer["kind"]=="read","targetSelection":if to.is_some(){"explicit-natural-consumer"}else{"unique-unfilled-typed-consumer"}}));},Err(e)=>unresolved.push(json!({"clause":clause,"reason":e}))}
  }else{unresolved.push(json!({"clause":clause,"reason":"dependent clause has no preceding source"}));}
 }
 n["inputs"]=inputs;witnesses.push(witness);nodes.push(n);
 }
 for n in &nodes{let required=if n["kind"]=="report"{BTreeSet::new()}else if n["kind"]=="read"{n["descriptor"]["inputSchema"]["required"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|p|format!("/{}",esc(p))).collect::<BTreeSet<_>>()}else{ports(n,false).into_iter().filter(|p|p.shape["optional"]!=true).map(|p|p.path).collect::<BTreeSet<_>>()};
 for p in required{if n["inputs"].pointer(&p).is_none()&&!links.iter().any(|e|e["toNode"]==n["id"]&&e["toPath"]==p){missing.push(json!({"node":n["id"],"inputPath":p,"originalSourceContract":if n["kind"]=="native"{n["capsule"]["digest"].clone()}else{n["descriptor"]["revision"].clone()}}));}}
 }
 let graph=json!({"nodes":nodes,"links":links});if !unresolved.is_empty()||!missing.is_empty(){return Ok(json!({"state":"workflow-objective-inputs-unresolved","originalObjective":objective,"partialGraph":graph,"unresolvedClauses":unresolved,"missingInputs":missing,"selectionWitnesses":witnesses,"bindingWitnesses":assignments,"noValuesInvented":true,"externalEffectsAuthorized":false}));}
 let result=compile(&json!({"objective":objective,"catalog":catalog,"nodes":graph["nodes"],"links":graph["links"],"grant":q["grant"]}),cancel)?;
 Ok(json!({"state":result["state"],"definition":result["definition"],"nativeObjectivePlan":{"originalObjective":objective,"nativeSelectedOperationCount":nodes.len(),"selectionWitnesses":witnesses,"bindingWitnesses":assignments,"graphNodeCount":nodes.len(),"graphLinkCount":links.len(),"sourceContractsUsed":true,"userSuppliedGraph":false,"noValuesInvented":true},"noConnectorExecuted":true,"externalEffectsAuthorized":false}))
}

/// Complete a source-derived partial task plan using focused owner-supplied
/// data. Existing operation choices, result bindings and original objective
/// are fixed; only genuinely missing source ports may receive new values.
pub(super) fn complete(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 stop(cancel)?;let prior=&q["partial"];let catalog=&q["catalog"];let clarification=field(q,"clarification")?;
 if prior["state"]!="workflow-objective-inputs-unresolved"||prior["externalEffectsAuthorized"]!=false||prior["noValuesInvented"]!=true||!prior["unresolvedClauses"].as_array().is_some_and(|v|v.is_empty()){
  return Err("E_SCOPE: focused input clarification requires a partial plan with uniquely established operations".into());
 }
 let objective=field(prior,"originalObjective")?;let mut nodes=prior["partialGraph"]["nodes"].as_array().cloned().ok_or("E_TYPE: retained objective graph")?;
 let links=prior["partialGraph"]["links"].clone();let old=prior["missingInputs"].as_array().ok_or("E_TYPE: retained input requirements")?;
 let mut missing=old.clone();let mut additions=Vec::new();
 for n in &nodes{if n["kind"]=="native"{native_skill::validate_capsule(&n["capsule"])?;}else if n["kind"]=="read"{
  let d=catalog["descriptors"].as_array().into_iter().flatten().find(|r|r["id"]==n["capability"]).ok_or("E_SCOPE: retained capability is no longer available")?;
  if *d!=n["descriptor"]{return Err("E_REVISION: retained read contract changed; source objective must be replanned".into());}
 }}
 for text in clarification.split(" and "){stop(cancel)?;let text=text.trim().trim_end_matches(['.','!']);let (all,raw)=text.strip_prefix("all ").map(|v|(true,v)).unwrap_or((false,text));
  let (phrase,v)=split_ci(raw," set to ").or_else(||raw.split_once(" = ")).or_else(||split_ci(raw," are ")).ok_or_else(||format!("E_INPUT: clarification needs an original input value: {text}"))?;
  let literal=value(v)?;let mut selected=Vec::new();for row in &missing{let node=field(row,"node")?;let path=field(row,"inputPath")?;let simple=matches(phrase,path);let qualified=phrase.strip_prefix("workflow ").and_then(|v|v.split_once(' ')).is_some_and(|(id,rest)|id==node&&matches(rest,path));
    if simple||qualified{selected.push((node.to_owned(),path.to_owned()));}}
  if selected.is_empty()||!all&&selected.len()!=1{return Err(format!("E_INPUT: clarification {phrase:?} matches {} missing original ports",selected.len()));}
  for (node,path) in selected{let n=nodes.iter_mut().find(|n|n["id"]==node).ok_or("E_INTEGRITY: retained clarification node absent")?;if n["inputs"].pointer(&path).is_some(){return Err("E_SCOPE: clarification cannot replace retained input".into());}
   let port=ports(n,false).into_iter().find(|p|p.path==path).ok_or("E_TYPE: missing original typed port no longer exists")?;
   if !accepts(&literal,&port.shape){return Err("E_TYPE: clarified input violates original source port".into());}insert(&mut n["inputs"],&parts(&path)?,&literal)?;
   missing.retain(|v|v["node"]!=node||v["inputPath"]!=path);additions.push(json!({"node":node,"inputPath":path,"value":literal,"originalClarification":text}));
  }
 }
 let mut bindings=prior["bindingWitnesses"].as_array().cloned().unwrap_or_default();bindings.extend(additions);
 if !missing.is_empty(){let mut next=prior.clone();next["partialGraph"]["nodes"]=json!(nodes);next["missingInputs"]=json!(missing);next["bindingWitnesses"]=json!(bindings);return Ok(next);}
 let result=compile(&json!({"objective":objective,"catalog":catalog,"nodes":nodes,"links":links,"grant":q["grant"]}),cancel)?;
 Ok(json!({"state":result["state"],"definition":result["definition"],"nativeObjectivePlan":{"originalObjective":objective,"origin":"continued-exact-source-objective","selectionWitnesses":prior["selectionWitnesses"],"bindingWitnesses":bindings,"graphNodeCount":nodes.len(),"graphLinkCount":links.as_array().map(Vec::len).unwrap_or(0),"sourceContractsUsed":true,"userSuppliedGraph":false,"noValuesInvented":true},"noConnectorExecuted":true,"externalEffectsAuthorized":false}))
}
