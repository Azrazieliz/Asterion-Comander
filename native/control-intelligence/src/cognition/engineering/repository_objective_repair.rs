//! An objective-derived isolated source repair search. It deliberately keeps
//! generated cases with one original objective distinct from independently
//! authored or independently sourced evaluation. The original source is
//! never modified and candidate selection does not inspect held cases.
use super::{analysis,digest,repository,repository_probes,required,resident_bytes};
use crate::cognition::continuation;
use serde_json::{json,Value};use std::sync::atomic::{AtomicBool,Ordering};
#[path="causal_repair_synthesis.rs"] mod causal_repair_synthesis;
#[path="repository_joint_semantic_repair.rs"] mod repository_joint_semantic_repair;
fn pin(q:&Value)->Result<String,String>{let mut identity=json!({"snapshot":required(q,"snapshot")?,"entries":required(q,"entries")?,"probeObjective":required(q,"probeObjective")?});if q["repairFromOriginalAuthoredEvidence"]==true{identity["repairFromOriginalAuthoredEvidence"]=json!(true);}if let Some(mode)=q.get("comparePlausibleRepairs"){identity["comparePlausibleRepairs"]=mode.clone();}digest("control.repository.objective-repair.input",&identity)}
fn suspended(state:&Value,blocker:Value)->Result<Value,String>{Ok(json!({"schema":"asterion.control.objective-source-repair/1","state":"suspended","complete":false,"objectiveComplete":false,"checkpoint":{"state":state,"digest":digest("control.repository.objective-repair.cursor",state)?},"blocker":blocker,
 "progress":{"stage":state["phase"],"editCandidate":state["at"],"assessmentCase":state["case"],"assessmentEntry":state["entry"]},"publicationAuthorized":false,"externalEffectsAuthorized":false}))}
fn finish(state:&Value,status:&str,detail:Value)->Result<Value,String>{let mut result=json!({"schema":"asterion.control.objective-source-repair/1","state":status,"complete":true,"objectiveComplete":false,"detail":detail,"originalObjectiveEvidence":state["report"],"candidate":state["proposal"],"selectedEdit":state["selectedEdit"],"selectedEdits":state["selectedEdits"],"searchDepth":state["depth"],"candidateRejections":state["candidateRejections"],"targetRankingHypotheses":state["targetRanks"],"originalSnapshotModified":false,"independentSourceEvaluationEstablished":false,"independentlyAuthoredCases":false,"generalEngineeringQualified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});if state["authoredMode"]==true{result["repairFromOriginalAuthoredEvidence"]=json!(true);result["originalAuthoredRepairEvidence"]=super::repository_authored_repair::summary(&state["report"]["sourceEntries"],&state["assessment"]);}Ok(result)}
fn escape(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
pub(super) fn variants(program:&Value,binding:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let (nodes,_)=analysis::inspect_nodes(program,None)?;
 let prefix=if program["body"]["op"]=="call"&&program["functions"].get(program["body"]["name"].as_str().unwrap_or("")).is_some(){format!("/functions/{}/body",escape(program["body"]["name"].as_str().unwrap()))}else{"/body".into()};
 let mut variants=vec![];
 // The exact linked root and original parameter signature establish
 // interchangeable input references without guessing their types from names.
 let mut source_parameters=std::collections::BTreeMap::<String,(String,String)>::new();
 if program["body"]["op"]=="call"{
  if let Some(root)=program["body"]["name"].as_str(){
   if let Some((parameters,original))=program["functions"][root]["parameters"].as_array().zip(binding["parameters"].as_array()){
    if parameters.len()==original.len(){
     for(i,(parameter,declared))in parameters.iter().zip(original).enumerate(){
      if let Some((name,ty))=parameter.as_str().zip(declared["type"].as_str()){
       source_parameters.insert(name.to_owned(),(ty.to_owned(),format!("/functions/{}/parameters/{i}",escape(root))));
      }
     }
    }
   }
  }
 }
 // Enumerate typed local substitutions across actual source expression
 // nodes, not text replacements or a hard-coded answer to an objective.
 for node in nodes{if c.load(Ordering::Acquire){return Err("E_CANCELLED: source mutation frontier".into());}
  // Source linkage has already established the reachable callable
  // closure. Explore every actual reached function, not merely the entry
  // body, so a caller objective can uncover a defect in its shared helper.
  let root_scope=node.path==prefix||node.path.strip_prefix(&prefix).is_some_and(|s|s.starts_with('/'));
  if !root_scope&&!node.path.starts_with("/functions/"){continue;}
  let original=program.pointer(&node.path).ok_or("E_INVARIANT: source edit path")?;
  // Source frontends may lower short-circuit boolean operators to
  // conditional expressions. Recover the equivalent connective family
  // rather than mutating only the compiler-introduced constant.
  if node.operation=="if"{
   let mut alternatives=vec![];
   let is_true=|v:&Value|v["op"]=="const"&&v["value"]==true;
   let is_false=|v:&Value|v["op"]=="const"&&v["value"]==false;
   if is_true(&original["then"]){
    alternatives.push(json!({"op":"if","condition":original["condition"],"then":original["else"],"else":{"op":"const","value":false}}));
   }
   if is_false(&original["else"]){
    alternatives.push(json!({"op":"if","condition":original["condition"],"then":{"op":"const","value":true},"else":original["then"]}));
   }
   // A conditional branch reversal is another generic possible semantic
   // change; actual source reconstruction and evidence must select it.
   alternatives.push(json!({"op":"if","condition":original["condition"],"then":original["else"],"else":original["then"]}));
   for replacement in alternatives{if replacement!=*original{
    variants.push(json!({"path":node.path,"field":"$expression","before":original,"after":replacement,"sourceNodeOperation":node.operation,"resultType":node.result_type}));
   }}
  }
  if node.operation=="var"{
   if let Some(name)=original["name"].as_str(){
    if let Some((ty,definition))=source_parameters.get(name){
     if node.lexical_definitions.get(name)==Some(definition){
      for (alternative,(other_ty,other_definition))in &source_parameters{
       if alternative!=name&&other_ty==ty&&node.lexical_definitions.get(alternative)==Some(other_definition){
        variants.push(json!({"path":node.path,"field":"name","before":name,"after":alternative,"sourceNodeOperation":"var","resultType":node.result_type,"originalSourceParameterType":ty,"originalDefinition":definition,"replacementDefinition":other_definition}));
       }
      }
     }
    }
   }
  }
  let (field,alternatives):(&str,Vec<Value>)=match node.operation.as_str(){
   "and"=>("op",vec![json!("or")]),"or"=>("op",vec![json!("and")]),
   "compare"=>("operator",["eq","ne","lt","le","gt","ge"].into_iter().map(|s|json!(s)).collect()),
   "integer"=>("operator",["add","sub","mul","div","mod"].into_iter().map(|s|json!(s)).collect()),
   "const" if original["value"].is_boolean()=>("value",vec![json!(!original["value"].as_bool().unwrap())]),
   _=>continue
  };
  if original.get(field).is_none(){continue;}
  for replacement in alternatives{if replacement!=original[field]{
    variants.push(json!({"path":node.path,"field":field,"before":original[field],"after":replacement,"sourceNodeOperation":node.operation,"resultType":node.result_type}));
  }}
 }
 // Consider the original linked helper sites before rewriting a caller;
 // independent downstream evaluation still selects the candidate.
 variants.sort_by_key(|v|v["path"].as_str().is_some_and(|path|path==prefix||path.strip_prefix(&prefix).is_some_and(|s|s.starts_with('/'))));
 Ok(variants)
}
fn expected(row:&Value)->Result<Option<(Value,bool)>,String>{
 let assessments=row["objectiveAssessment"].as_array();
 if let Some(rows)=assessments.filter(|r|!r.is_empty()){
  let first=rows[0]["expected"].clone();
  if rows.iter().any(|r|r["expected"]!=first){return Err("E_OBJECTIVE: explicit source requirements conflict on a generated input".into());}
  return Ok(Some((first,true)));
 }
 // An explicitly source-relative target with an unrepresentable or
 // unobserved reference does not establish a preservation expectation.
 // Do not transform missing behavioral evidence into a fabricated value.
 if row.get("sourceRelativeReferenceExcluded").is_some()||row.get("sourceRelativeReferenceUnqualified").is_some(){return Ok(None);}
 if row["state"]=="observed-completion"{Ok(Some((row["output"].clone(),false)))}else{Ok(None)}
}
fn apply(program:&mut Value,mutation:&Value)->Result<(),String>{
 let node=program.pointer_mut(mutation["path"].as_str().ok_or("E_SOURCE: edit path")?).ok_or("E_SOURCE: edit target")?;
 let field=mutation["field"].as_str().ok_or("E_SOURCE: edit field")?;
 if field=="$expression"{if *node!=mutation["before"]{return Err("E_REVISION: original source expression changed".into());}*node=mutation["after"].clone();}
 else{if node[field]!=mutation["before"]{return Err("E_REVISION: original edit operand changed".into());}node[field]=mutation["after"].clone();}
 Ok(())
}
pub(super) fn materialize(original:&Value,edits:&Value)->Result<Value,String>{
 let mut program=original.clone();
 for mutation in edits.as_array().ok_or("E_CHECKPOINT: edit sequence")?{apply(&mut program,mutation)?;}
 analysis::pure_closed(&program)?;Ok(program)
}
// The original declarative objective can require computation absent from
// all original source nodes. Compile a fully specified typed output relation
// into an isolated native construction, rather than only substituting nodes.
fn source_fields<'a>(program:&'a Value,binding:&'a Value)->Option<std::collections::BTreeMap<&'a str,(&'a str,&'a str)>>{
 if program["body"]["op"]!="call"{return None;}
 let root=program["body"]["name"].as_str()?;let function=&program["functions"][root];
 let parameters=function["parameters"].as_array()?;let declared=binding["parameters"].as_array()?;
 if parameters.len()!=declared.len(){return None;}
 let mut fields=std::collections::BTreeMap::new();
 for (parameter,source)in parameters.iter().zip(declared){fields.insert(source["name"].as_str()?,(parameter.as_str()?,source["type"].as_str()?));}
 Some(fields)
}
fn lower_source_field(path:&Value,fields:&std::collections::BTreeMap<&str,(&str,&str)>)->Option<(Value,String)>{
 let path=path.as_array()?;if path.len()!=1{return None;}let (name,ty)=fields.get(path[0].as_str()?)?;
 Some((json!({"op":"var","name":name}),ty.to_string()))
}
fn lower_source_literal(value:&Value)->Option<(Value,String)>{
 let ty=if value.is_string(){"String"}else if value.is_boolean(){"boolean"}else if value.as_i64().is_some_and(|v|i32::try_from(v).is_ok()){"int"}else{return None;};
 Some((json!({"op":"const","value":value}),ty.into()))
}
fn lower_output_expression(node:&Value,fields:&std::collections::BTreeMap<&str,(&str,&str)>)->Option<(Value,String)>{
 match node["op"].as_str()?{
  "input-field"=>lower_source_field(&node["path"],fields),
  "literal"=>lower_source_literal(&node["value"]),
  "concat"=>{let mut items=node["parts"].as_array()?.iter();let (mut result,ty)=lower_output_expression(items.next()?,fields)?;if ty!="String"{return None;}
   for item in items{let (term,ty)=lower_output_expression(item,fields)?;if ty!="String"{return None;}result=json!({"op":"concat","args":[result,term]});}Some((result,"String".into()))},
  _=>None
 }
}
fn composed_output_mutation(program:&Value,binding:&Value,report:&Value)->Option<Value>{
 if binding["returnType"]!="String"{return None;}
 let fields=source_fields(program,binding)?;let root=program["body"]["name"].as_str()?;let function=&program["functions"][root];
 let rules=report["objectiveAssessments"].as_array()?.iter().filter_map(|row|{
  let rule=&row["contract"];let body=&rule["contract"];
  if body["conditions"].as_array().is_some_and(Vec::is_empty)&&body["expectedOutputExpression"]["op"]=="concat"{Some(rule)}else{None}
 }).collect::<Vec<_>>();
 let rule=*rules.first()?;if rules.iter().any(|r|r["contract"]["expectedOutputExpression"]!=rule["contract"]["expectedOutputExpression"]){return None;}
 let expression=&rule["contract"]["expectedOutputExpression"];
 let (after,ty)=lower_output_expression(expression,&fields)?;let before=&function["body"];if *before==after||ty!="String"{return None;}
 Some(json!({"path":format!("/functions/{}/body",escape(root)),"field":"$expression","before":before,"after":after,"sourceNodeOperation":"original-objective-expression-construction","resultType":"string","sourceContractId":rule["id"],"originalOutputExpression":expression,"existingOperationSubstitutionOnly":false}))
}
// Exact integer difference constraints for relational guards. For integer
// operands x<y is x-y<=-1, and equality gives two zero bounds. An inconsistent
// negative cycle or a disequality contradicted by implied equality proves
// impossibility without sampling source behavior or assuming precedence.
fn inconsistent_integer_order(a:&[Value],b:&[Value])->bool{
 use std::collections::{BTreeMap,BTreeSet};
 let mut names=BTreeSet::from(["$zero".to_owned()]);let mut edges=Vec::<(String,String,i128)>::new();let mut unequal=vec![];
 for r in a.iter().chain(b){
  if r["numericPolicy"]=="finite-ecmascript-number"{continue;}
  let Some(op)=r["operator"].as_str().filter(|v|matches!(*v,"eq"|"ne"|"lt"|"le"|"gt"|"ge"))else{continue;};
  let lhs=format!("field:{}",r["path"]);
  let rhs=if let Some(e)=r.get("valueExpression"){
   if e["op"]!="input-field"||e["shape"]["kind"]!="integer"{continue;}
   format!("field:{}",e["path"])
  }else if let Some(n)=r.get("value").and_then(Value::as_i64){
   let rhs=format!("integer:{n}");edges.push(("$zero".into(),rhs.clone(),n as i128));edges.push((rhs.clone(),"$zero".into(),-(n as i128)));rhs
  }else{continue;};
  names.insert(lhs.clone());names.insert(rhs.clone());
  // An edge u -> v of weight w records v-u <= w.
  match op{
   "eq"=>{edges.push((lhs.clone(),rhs.clone(),0));edges.push((rhs,lhs,0));},
   "ne"=>unequal.push((lhs,rhs)),
   "lt"=>edges.push((rhs,lhs,-1)),
   "le"=>edges.push((rhs,lhs,0)),
   "gt"=>edges.push((lhs,rhs,-1)),
   "ge"=>edges.push((lhs,rhs,0)),
   _=>unreachable!()
  }
 }
 // Sparse Bellman-Ford, not a dense quadratic matrix. All vertices have
 // implicit zero-distance super-source edges for cycle detection.
 let vertices=names.into_iter().enumerate().map(|(i,name)|(name,i)).collect::<BTreeMap<_,_>>();
 let n=vertices.len();
 let edges=edges.into_iter().map(|(u,v,w)|(vertices[&u],vertices[&v],w)).collect::<Vec<_>>();
 let mut distance=vec![0i128;n];
 for turn in 0..n{
  let mut changed=false;
  for &(u,v,w) in &edges{if let Some(value)=distance[u].checked_add(w){if value<distance[v]{distance[v]=value;changed=true;}}}
  if !changed{break;}
  if turn+1==n{return true;}
 }
 let upper=|from:usize,to:usize|{
  let mut d=vec![None;n];d[from]=Some(0i128);
  for _ in 1..n{let mut changed=false;for &(u,v,w) in &edges{
   if let Some(value)=d[u].and_then(|x|x.checked_add(w)){if d[v].is_none_or(|old|value<old){d[v]=Some(value);changed=true;}}
  }if !changed{break;}}
  d[to]
 };
 unequal.into_iter().any(|(a,b)|{let x=vertices[&a];let y=vertices[&b];upper(x,y).is_some_and(|v|v<=0)&&upper(y,x).is_some_and(|v|v<=0)})
}
// Exact equality/disequality refutation of overlapping declared guards.
// An unproved overlap is not resolved by inventing precedence between
// potentially different owner requirements.
fn mutually_exclusive(a:&[Value],b:&[Value])->bool{
 use std::collections::{BTreeMap,BTreeSet};
 let mut eq=vec![];let mut ne=vec![];let mut constants=BTreeSet::new();let mut parent=BTreeMap::<String,String>::new();
 for r in a.iter().chain(b){
  if r["numericPolicy"]=="finite-ecmascript-number"{continue;}
  let Some(op)=r["operator"].as_str().filter(|v|matches!(*v,"eq"|"ne"))else{continue;};
  let lhs=format!("field:{}",r["path"]);
  let rhs=if let Some(expression)=r.get("valueExpression"){
   if expression["op"]!="input-field"{continue;}format!("field:{}",expression["path"])
  }else if let Some(value)=r.get("value"){let term=format!("literal:{value}");constants.insert(term.clone());term}else{continue;};
  parent.entry(lhs.clone()).or_insert_with(||lhs.clone());parent.entry(rhs.clone()).or_insert_with(||rhs.clone());
  if op=="eq"{eq.push((lhs,rhs));}else{ne.push((lhs,rhs));}
 }
 fn root(parent:&BTreeMap<String,String>,key:&str)->String{
  let mut root=key.to_owned();while let Some(next)=parent.get(&root){if *next==root{break;}root=next.clone();}root
 }
 for(a,b)in eq{let ra=root(&parent,&a);let rb=root(&parent,&b);if ra!=rb{parent.insert(ra,rb);}}
 if ne.iter().any(|(a,b)|root(&parent,a)==root(&parent,b)){return true;}
 let mut assigned=BTreeMap::<String,String>::new();
 for value in constants{let r=root(&parent,&value);if assigned.insert(r,value.clone()).is_some_and(|previous|previous!=value){return true;}}
 inconsistent_integer_order(a,b)
}
fn guarded_output_mutation(program:&Value,binding:&Value,report:&Value)->Option<Value>{
 let fields=source_fields(program,binding)?;let root=program["body"]["name"].as_str()?;let function=&program["functions"][root];
 let return_type=binding["returnType"].as_str()?;let rules=report["objectiveAssessments"].as_array()?;
 let mut guards=vec![];let mut relational=false;
 for row in rules{
  let rule=&row["contract"];let body=&rule["contract"];let conditions=body["conditions"].as_array()?;
  if conditions.is_empty(){return None;}
  let mut terms=vec![];
  for condition in conditions{
   let (lhs,ty)=lower_source_field(&condition["path"],&fields)?;
   let (rhs,rty)=if let Some(expression)=condition.get("valueExpression"){
    relational=true;lower_output_expression(expression,&fields)?
   }else{lower_source_literal(condition.get("value")?)?};
   if ty!=rty{return None;}
   let op=condition["operator"].as_str()?;if !matches!(op,"eq"|"ne"|"lt"|"le"|"gt"|"ge"){return None;}
   let mut comparison=json!({"op":"compare","operator":op,"args":[lhs,rhs]});
   if !matches!(op,"eq"|"ne"){if ty!="int"{return None;}comparison["numeric"]=json!("exact-real");}
   terms.push(comparison);
  }
  let (result,ty)=if let Some(expression)=body.get("expectedOutputExpression"){lower_output_expression(expression,&fields)?}else{lower_source_literal(body.get("expectedOutput")?)?};
  if ty!=return_type{return None;}
  let guard=if terms.len()==1{terms.pop()?}else{json!({"op":"and","items":terms})};
  guards.push((conditions,guard,result,rule["id"].clone()));
 }
 if !relational||guards.is_empty(){return None;}
 for i in 0..guards.len(){for j in i+1..guards.len(){if guards[i].2!=guards[j].2&&!mutually_exclusive(guards[i].0,guards[j].0){return None;}}}
 let before=&function["body"];let mut after=before.clone();
 for (_,guard,result,_)in guards.iter().rev(){after=json!({"op":"if","condition":guard,"then":result,"else":after});}
 if after==*before{return None;}
 Some(json!({"path":format!("/functions/{}/body",escape(root)),"field":"$expression","before":before,"after":after,"sourceNodeOperation":"original-objective-guarded-construction","resultType":return_type,"sourceContractIds":guards.iter().map(|r|r.3.clone()).collect::<Vec<_>>(),"guardedFallbackPreservesOriginalComputation":true,"guardOverlapEvidence":"exact equality or integer difference-constraint contradiction or identical consequent","existingOperationSubstitutionOnly":false}))
}
/// Extend or restrict an original Boolean predicate only in objectively
/// contradicted regions, preserving its original behavior everywhere else.
/// Equality guards use the exact Rust frontend singleton-membership form.
fn rust_objective_guard(program:&Value,binding:&Value,report:&Value)->Option<Value>{
 if binding["schema"]!="asterion.control.rust-source-binding/1"||binding["returnProjection"]!="boolean"{return None;}
 let parameters=binding["originalDeclaredValueSignature"]["parameters"].as_object()?;let rules=report["objectiveAssessments"].as_array()?;let mut selected=vec![];
 for row in rules.iter().filter(|r|r["observedContradictions"].as_u64().unwrap_or(0)>0){
  let body=&row["contract"]["contract"];let output=body["expectedOutput"].as_bool()?;let conditions=body["conditions"].as_array()?;if conditions.is_empty(){return None;}
  for other in rules{let ob=&other["contract"]["contract"];if ob["expectedOutput"].as_bool()!=Some(output)&&!mutually_exclusive(conditions,ob["conditions"].as_array()?){return None;}}
  let mut guard=None;for term in conditions{if term["operator"]!="eq"{return None;}let p=term["path"].as_array()?.first()?.as_str()?;if term["path"].as_array()?.len()!=1||p.contains('/')||p.contains('~'){return None;}let ty=parameters.get(p)?.as_str()?;let v=term.get("value")?;
   let scalar=match ty{"Str"=>v.is_string(),"Bool"=>v.is_boolean(),"I64"=>v.as_i64().is_some(),"U64"=>v.as_u64().is_some(),"I32"=>v.as_i64().is_some_and(|x|i32::try_from(x).is_ok()),"U32"=>v.as_u64().is_some_and(|x|u32::try_from(x).is_ok()),"Usize"=>v.as_u64().is_some_and(|x|u32::try_from(x).is_ok()),_=>false};if !scalar{return None;}let eq=json!({"op":"compare","operator":"in","args":[{"op":"input","path":format!("/{p}")},{"op":"array","items":[{"op":"const","value":v}]}]});guard=Some(match guard{None=>eq,Some(previous)=>json!({"op":"and","items":[previous,eq]})});}
  selected.push((guard?,output,row["contract"]["id"].clone()));
 }
 if selected.is_empty(){return None;}let before=&program["body"];let mut after=before.clone();for (guard,expected,_) in &selected{after=if *expected{json!({"op":"or","items":[after,guard]})}else{json!({"op":"if","condition":guard,"then":{"op":"const","value":false},"else":after})};}
 Some(json!({"path":"/body","field":"$expression","before":before,"after":after,"sourceNodeOperation":"original-objective-contradiction-region-construction","resultType":"boolean","sourceContractIds":selected.iter().map(|r|r.2.clone()).collect::<Vec<_>>(),"guardedFallbackPreservesOriginalComputation":true,"existingOperationSubstitutionOnly":false}))
}
fn seed_frontier(program:&Value,binding:&Value,report:&Value,snapshot:&Value,linked:&Value,grant:&Value,memory:u64,c:&AtomicBool)->Result<(Vec<Value>,Vec<String>),String>{
 let mut seen=vec![digest("control.objective.repair.program",program)?];let mut candidates=vec![];
 // Evidence-derived structural construction precedes local mutation when
 // actual requirements/observations provide a new computation. All such
 // candidates still require exact original source reification and replay.
 let mut structural=causal_repair_synthesis::derive(program,report,grant,memory,c)?;
 // A single-site causal search may have no complete explanation. Derive
 // actual coupled source constraints before the generic edit breadth search;
 // preserve each non-overlapping lexical revision in one frozen hypothesis.
 if structural.is_empty(){for mutations in causal_repair_synthesis::derive_joint(program,report,grant,memory,c)?{let chain=json!(mutations);let changed=materialize(program,&chain)?;let id=digest("control.objective.repair.program",&changed)?;if !seen.contains(&id){seen.push(id.clone());candidates.push(json!({"edits":chain,"programDigest":id,"jointSourceDerivedRepairMechanism":true}));}}}
 if let Some(v)=rust_objective_guard(program,binding,report){structural.push(v);}structural.extend(super::transfer_behavior_regions::derive(program,binding,report,memory,c)?);structural.extend(super::transfer_value_regions::derive(program,binding,report,memory,c)?);
 for mutation in structural{let chain=json!([mutation]);let changed=materialize(program,&chain)?;let id=digest("control.objective.repair.program",&changed)?;if !seen.contains(&id){seen.push(id.clone());candidates.push(json!({"edits":chain,"programDigest":id}));}}
 // Exact source-spelling opportunities remain a separately re-lowered
 // candidate family before unconstrained local semantic variations.
 let source_candidates=if binding["schema"]=="asterion.control.python-source-binding/1"{super::python_source::source_token_frontier(snapshot,linked,memory,c)?}
 else if linked["entry"]["language"]=="rust"{super::rust_source_frontier::frontier(snapshot,linked,memory,c)?}else if matches!(linked["entry"]["language"].as_str(),Some("typescript"|"c"|"cpp")){super::typescript_repository::frontier(snapshot,linked,memory,c)?}else{vec![]};
 for chain in source_candidates{
  let chain=json!(chain);let changed=materialize(program,&chain)?;let id=digest("control.objective.repair.program",&changed)?;
  if !seen.contains(&id){seen.push(id.clone());candidates.push(json!({"edits":chain,"programDigest":id}));}
 }
 let mut alternatives=variants(program,binding,c)?;if let Some(construction)=composed_output_mutation(program,binding,report){alternatives.push(construction);}
 if let Some(construction)=guarded_output_mutation(program,binding,report){alternatives.push(construction);}
 for mutation in alternatives{
  let chain=json!([mutation]);let changed=materialize(program,&chain)?;let id=digest("control.objective.repair.program",&changed)?;
  if !seen.contains(&id){seen.push(id.clone());candidates.push(json!({"edits":chain,"programDigest":id}));}
 }
 Ok((candidates,seen))
}
fn expand_parent(state:&mut Value,memory:u64,c:&AtomicBool)->Result<(),String>{
 let at=state["expandAt"].as_u64().unwrap_or(0)as usize;
 let parents=state["frontier"].as_array().ok_or("E_CHECKPOINT: source repair breadth frontier")?;
 let Some(parent)=parents.get(at)else{return Ok(());};
 let mut chain=parent["edits"].as_array().ok_or("E_CHECKPOINT: source repair edit sequence")?.clone();
 let original=&state["original"]["program"];let program=materialize(original,&json!(chain))?;
 let mut successors=vec![];
 let mut seen=state["seen"].as_array().ok_or("E_CHECKPOINT: source repair deduplication")?.iter().filter_map(Value::as_str).map(str::to_owned).collect::<std::collections::BTreeSet<_>>();
 let mut added=vec![];
 for mutation in variants(&program,&state["original"]["originalEntryBinding"],c)?{
  let mut changed=program.clone();apply(&mut changed,&mutation)?;analysis::pure_closed(&changed)?;
  let id=digest("control.objective.repair.program",&changed)?;
  if seen.insert(id.clone()){chain.push(mutation);successors.push(json!({"edits":chain,"programDigest":id}));chain.pop();added.push(json!(id));}
 }
 let need=resident_bytes(&json!({"successors":successors,"seen":added}))?.saturating_mul(4);if need>memory{return Err(format!("E_RESOURCE: renewable source repair frontier expansion requires {need} bytes"));}
 state["seen"].as_array_mut().unwrap().extend(added);
 state["nextFrontier"].as_array_mut().ok_or("E_CHECKPOINT: next breadth frontier")?.extend(successors);
 state["expandAt"]=json!(at+1);Ok(())
}
fn emit_program(snapshot:&Value,entry:&Value,linked:&Value,program:&Value,allow_minimal:bool,c:&AtomicBool)->Result<(Value,Value),String>{
 analysis::pure_closed(program)?;
 let binding=&linked["originalEntryBinding"];let path=binding["sourcePath"].as_str().ok_or("E_SOURCE: exact original source path")?;
 let mut revised=snapshot.clone();let file=revised["files"].as_array_mut().ok_or("E_SOURCE: exact original source")?.iter_mut().find(|f|f["path"]==path).ok_or("E_SOURCE: source edit unit absent")?;
 let source=file["source"].as_str().ok_or("E_SOURCE: source edit original bytes")?;
 let proposal=match entry["language"].as_str(){
  Some("kotlin")=>crate::reasoning::source::kotlin::emit(binding,source,&program,linked,entry),
  Some("java")=>{
   if allow_minimal{
    match crate::reasoning::source::java_values::emit_minimal(binding,source,program,linked)?{
     Some(proposal)=>Ok(proposal),None=>crate::reasoning::source::java_values::emit(binding,source,program,linked,entry)
    }
   }else{crate::reasoning::source::java_values::emit(binding,source,program,linked,entry)}
  },
  Some("rust")=>super::rust_source::structural_root_patch(snapshot,linked,program,c),
  Some("python")=>super::python_source::emit(&json!({"binding":binding,"source":source,"program":program})),
  _=>Err("E_UNSUPPORTED: original source reconstruction for this language is not available in objective repair".into())
 }?;
 let replacement=proposal["replacementSource"].as_str().ok_or("E_SOURCE: exact candidate source text")?;
 if replacement==source||proposal["nativeAuthoredSource"]!=true&&proposal["nativeAuthoredReplacement"]!=true{return Err("E_SOURCE: non-native or unchanged source candidate".into());}
 file["source"]=json!(replacement);if file.get("sha256").is_some(){file["sha256"]=json!(asterion_store::persistence::hash(replacement.as_bytes()));}
 revised["revision"]=json!(format!("isolated-objective:{}",digest("control.objective.repair.candidate",&json!({"original":snapshot["revision"],"proposal":proposal}))?));
 Ok((revised,proposal))
}
/// A change inside a reached source function must be emitted at that
/// original declaration, not inlined into the public caller. Re-import the
/// helper as its own entry to obtain exact source coordinates and preserve
/// all other callers. The outer caller is then independently re-linked.
fn symbol_signature(row:&Value)->String{json!({"path":row["path"],"type":row["type"],"symbol":row["symbol"],"parameterTypes":row["parameterTypes"],"returnType":row["returnType"],"receiverOwner":row["receiverOwner"]}).to_string()}
fn remap_callable_names(value:&mut Value,rename:&std::collections::BTreeMap<String,String>)->bool{match value{
 Value::Object(node)=>{if node.get("op").and_then(Value::as_str)==Some("call"){let Some(name)=node.get("name").and_then(Value::as_str).and_then(|id|rename.get(id))else{return false;};node.insert("name".into(),json!(name));}node.values_mut().all(|v|remap_callable_names(v,rename))},
 Value::Array(values)=>values.iter_mut().all(|v|remap_callable_names(v,rename)),_=>true}}
fn emit_interprocedural(snapshot:&Value,entry:&Value,original:&Value,program:&Value,memory:u64,c:&AtomicBool)->Result<Option<(Value,Value)>,String>{
 if entry["language"]=="rust"{return super::rust_structural_source::materialize(snapshot,original,program,memory,c);}
 let root=original["program"]["body"]["name"].as_str().unwrap_or("");
 let old=original["program"]["functions"].as_object().ok_or("E_SCOPE: linked source functions")?;let new=program["functions"].as_object().ok_or("E_SCOPE: candidate linked source functions")?;
 if old.len()!=new.len()||old.keys().ne(new.keys()){return Ok(None);}
 let changed=old.iter().filter(|(k,v)|new.get(*k)!=Some(*v)).map(|(k,_)|k.as_str()).collect::<Vec<_>>();
 if changed.iter().all(|v|*v==root){return Ok(None);}
 if program["body"]!=original["program"]["body"]{return Err("E_UNSUPPORTED: interprocedural candidate changed original public entry binding".into());}
 let symbols=original["resolvedSymbols"].as_array().ok_or("E_EVIDENCE: original reached declarations")?;
 let mut old_by_signature=std::collections::BTreeMap::<String,String>::new();for row in symbols{let id=row["qualifiedSymbol"].as_str().ok_or("E_EVIDENCE: original declaration identity")?;if old_by_signature.insert(symbol_signature(row),id.into()).is_some(){return Err("E_EVIDENCE: ambiguous original callable identity".into());}}
 let caller_changed=changed.iter().any(|id|*id==root);let mut revised=snapshot.clone();let mut proposals=vec![];
 // A preceding token edit can relocate a later method. Re-link each
 // declaration against current isolated source bytes, then translate call
 // identities by complete path/signature witnesses, never by string guess.
 for id in changed{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: interprocedural repair emission".into());}
  let Some(symbol)=symbols.iter().find(|r|r["qualifiedSymbol"]==id)else{return Err("E_EVIDENCE: original helper declaration identity unavailable".into());};
  let language=entry["language"].as_str().unwrap_or("python");let helper=if id==root{entry.clone()}else{match language{
   "java"=>json!({"language":"java","path":symbol["path"],"type":symbol["type"],"symbol":symbol["symbol"],"parameterTypes":symbol["parameterTypes"]}),
   "kotlin" if symbol["receiverOwner"].is_null()=>json!({"language":"kotlin","path":symbol["path"],"symbol":symbol["symbol"],"parameterTypes":symbol["parameterTypes"]}),
   "python"=>json!({"module":symbol["module"],"symbol":symbol["symbol"],"language":"python"}),
   _=>return Err("E_UNSUPPORTED: original helper source declaration cannot be addressed".into())}};
  let linked=link(&revised,&helper,memory,c)?;let mut helper_program=linked["program"].clone();
  let mut rename=std::collections::BTreeMap::<String,String>::new();for row in linked["resolvedSymbols"].as_array().ok_or("E_EVIDENCE: current isolated reached declarations")?{let current=row["qualifiedSymbol"].as_str().ok_or("E_EVIDENCE: current isolated declaration identity")?;let prior=old_by_signature.get(&symbol_signature(row)).ok_or("E_EVIDENCE: current source declaration absent from original closure")?;if rename.insert(prior.clone(),current.into()).is_some(){return Err("E_EVIDENCE: ambiguous relocated callable".into());}}
  let current=rename.get(id).ok_or("E_EVIDENCE: helper declaration was not re-linked")?;
  if helper_program["body"]["name"]!=current.as_str(){return Err("E_EVIDENCE: re-linked helper target identity changed".into());}
  let mut expected=original["program"]["functions"][id].clone();if !remap_callable_names(&mut expected,&rename)||helper_program["functions"][current]!=expected{return Err("E_EVIDENCE: independently linked helper differs from original reached declaration".into());}
  let mut replacement=program["functions"][id].clone();if !remap_callable_names(&mut replacement,&rename){return Err("E_EVIDENCE: candidate invokes an unlinked source callable".into());}
  helper_program["functions"][current]=replacement;analysis::pure_closed(&helper_program)?;
  let (next,mut proposal)=emit_program(&revised,&helper,&linked,&helper_program,true,c)?;revised=next;
  proposal["originalReachedHelper"]=symbol.clone();proposal["originalCallableIdentity"]=json!(id);proposal["currentCallableIdentity"]=json!(current);proposals.push(proposal);
 }
 let mut proposal=if proposals.len()==1{proposals.pop().unwrap()}else{
  let before=snapshot["files"].as_array().ok_or("E_SOURCE: original source units")?;let after=revised["files"].as_array().ok_or("E_SOURCE: isolated revised source units")?;
  let mut edits=vec![];for original in before{let path=original["path"].as_str().ok_or("E_SOURCE: original file path")?;let Some(updated)=after.iter().find(|f|f["path"]==path)else{return Err("E_SOURCE: isolated candidate removed source unit".into());};if updated["source"]!=original["source"]{
   let old=original["source"].as_str().ok_or("E_SOURCE: original exact bytes")?;let new=updated["source"].as_str().ok_or("E_SOURCE: revised exact bytes")?;edits.push(json!({"path":path,"beforeSha256":asterion_store::persistence::hash(old.as_bytes()),"afterSha256":asterion_store::persistence::hash(new.as_bytes()),"replacementSource":new}));}}
  if edits.is_empty(){return Err("E_EVIDENCE: interprocedural candidate made no source changes".into());}
  json!({"state":"source-proposed","schema":"asterion.control.interprocedural-source-set/1","sourceEdits":edits,"individualDeclarationProposals":proposals,"nativeAuthoredSource":true,"publicationAuthorized":false,"originalSnapshotModified":false})
 };
 proposal["interproceduralExactHelperEdit"]=json!(true);proposal["originalPublicEntry"]=entry.clone();proposal["callerSourceReconstructionUsed"]=json!(caller_changed);Ok(Some((revised,proposal)))
}
fn reject(state:&mut Value,stage:&str,detail:Value){
 if !state["candidateRejections"].is_array(){state["candidateRejections"]=json!([]);}
 let record=json!({"candidate":state["at"],"depth":state["depth"],"stage":stage,"detail":detail});
 state["candidateRejections"].as_array_mut().unwrap().push(record);
 state["rejected"]=json!(state["rejected"].as_u64().unwrap_or(0)+1);
}
fn next_variant(state:&mut Value){let next=state["at"].as_u64().unwrap_or(0)+1;state["at"]=json!(next);state["phase"]=json!("candidate");for k in ["proposal","revised","candidateProgram","comparisonProgram","vm","assessment","case","entry","selectedEdit","selectedEdits"]{state[k]=Value::Null;}}
fn link(snapshot:&Value,entry:&Value,memory:u64,c:&AtomicBool)->Result<Value,String>{repository::import(&json!({"snapshot":snapshot,"entry":entry,"grant":{"memoryBytes":memory}}),c)}
// Source declaration identities include byte locations. A token edit can
// shift later declarations without changing their exact callable identity.
// Only a complete one-to-one signature/path correspondence permits an
// alpha comparison; no source body or callable substitution is accepted.
pub(super) fn alpha_relinked_program(original:&Value,linked:&Value)->Result<Option<(Value,usize)>,String>{
 // A pure single-module Rust root has no reached declaration IDs to relocate.
 // Exact original source signature and an empty native function closure are
 // necessary; absence of the module linker metadata alone is not evidence.
 if original["singleModuleProfile"]==true&&linked["singleModuleProfile"]==true&&original["entry"]["language"]=="rust"&&linked["entry"]["language"]=="rust"{
  let a=&original["originalEntryBinding"];let b=&linked["originalEntryBinding"];
  if a["sourcePath"]==b["sourcePath"]&&a["entry"]==b["entry"]&&a["originalDeclaredValueSignature"].is_object()&&a["originalDeclaredValueSignature"]==b["originalDeclaredValueSignature"]&&original["program"]["functions"].as_object().is_some_and(|o|o.is_empty())&&linked["program"]["functions"].as_object().is_some_and(|o|o.is_empty()){
   analysis::pure_closed(&linked["program"])?;return Ok(Some((linked["program"].clone(),0)));
  }
  if !original["resolvedSymbols"].is_array()||!linked["resolvedSymbols"].is_array(){return Ok(None);}
 }
 fn signatures(linked:&Value)->Option<std::collections::BTreeMap<String,String>>{
  let mut out=std::collections::BTreeMap::new();
  for row in linked["resolvedSymbols"].as_array()?{
   let id=row["qualifiedSymbol"].as_str()?;
   let key=json!({"path":row["path"],"type":row["type"],"symbol":row["symbol"],"parameterTypes":row["parameterTypes"],"returnType":row["returnType"]}).to_string();
   if out.insert(key,id.to_owned()).is_some(){return None;}
  }
  Some(out)
 }
 let Some((old,new))=signatures(original).zip(signatures(linked))else{return Ok(None);};
 if old.len()!=new.len()||!old.keys().eq(new.keys()){return Ok(None);}
 let rename=new.iter().map(|(key,new_id)|(new_id.clone(),old[key].clone())).collect::<std::collections::BTreeMap<_,_>>();
 if rename.len()!=new.len(){return Ok(None);}
 let changed=rename.iter().filter(|(a,b)|a!=b).count();
 let mut program=linked["program"].clone();
 let Some(functions)=program["functions"].as_object_mut()else{return Ok(None);};
 let mut replaced=serde_json::Map::new();
 for (name,body)in std::mem::take(functions){
  let Some(target)=rename.get(&name)else{return Ok(None);};
  if replaced.insert(target.clone(),body).is_some(){return Ok(None);}
 }
 *functions=replaced;
 fn rename_calls(value:&mut Value,rename:&std::collections::BTreeMap<String,String>)->bool{
  match value{
   Value::Object(node)=>{
    if node.get("op").and_then(Value::as_str)==Some("call"){
     let Some(name)=node.get("name").and_then(Value::as_str).and_then(|id|rename.get(id))else{return false;};
     node.insert("name".into(),json!(name));
    }
    node.values_mut().all(|v|rename_calls(v,rename))
   },
   Value::Array(values)=>values.iter_mut().all(|v|rename_calls(v,rename)),
   _=>true
  }
 }
 if !rename_calls(&mut program,&rename){return Ok(None);}
 Ok(Some((program,changed)))
}
fn relink_candidate(snapshot:&Value,entry:&Value,original:&Value,program:&Value,mut revised:Value,mut proposal:Value,memory:u64,c:&AtomicBool)->Result<(Value,Value,Value),String>{
 let first=link(&revised,entry,memory,c);
 if proposal["nativeStructuralRootReconstruction"]==true||proposal["nativeStructuralBooleanReconstruction"]==true{
  let linked=first?;let intended=digest("control.engineering.source",program)?;if linked["programDigest"]!=intended{return Err("E_EVIDENCE: structural Rust reconstruction did not independently reproduce frozen semantic expression".into());}
  proposal["actualCallerRelinkExactProgramDigest"]=json!(true);proposal["actualCallerRelinkedProgramDigest"]=linked["programDigest"].clone();return Ok((revised,proposal,linked));
 }
 if proposal["interproceduralExactHelperEdit"]==true{
  let linked=first?;let intended=digest("control.engineering.source",program)?;let exact=linked["programDigest"]==intended;
  let alpha=if exact{Some((linked["program"].clone(),0))}else{alpha_relinked_program(original,&linked)?};
  let Some((relinked,relocations))=alpha else{return Err("E_EVIDENCE: changed helper did not preserve the exact public linkage".into());};
  let equal=digest("control.engineering.source",&relinked)?==intended;
  if !equal{let proof=super::source_alias_proof::prove(program,&relinked,memory,c)?;if proof["state"]!="lexical-source-equivalent"{return Err("E_EVIDENCE: original helper source repair did not reproduce intended caller semantics".into());}proposal["actualCallerRelinkLexicalAliasProof"]=proof;}
  proposal["actualCallerRelinkExactProgramDigest"]=json!(exact);proposal["actualCallerRelinkAlphaEquivalent"]=json!(equal);proposal["actualCallerRelinkLexicalAliasEquivalent"]=json!(!equal);proposal["actualCallerIdentityRelocations"]=json!(relocations);proposal["actualCallerRelinkedProgramDigest"]=linked["programDigest"].clone();if proposal["nativeStructuralMultiDeclarationReconstruction"]==true{proposal["entireOriginalRustRepositoryClosureRelinked"]=json!(true);}
  return Ok((revised,proposal,linked));
 }
 if proposal["minimalSourceTokenEdits"]==true{
  let intended=digest("control.engineering.source",program)?;
  match first{
   Ok(linked)=>{
    let exact=linked["programDigest"]==intended;
    let alpha=if exact{Some((linked["program"].clone(),0))}else{alpha_relinked_program(original,&linked)?};
    if let Some((relinked,relocations))=alpha{
     if digest("control.engineering.source",&relinked)?==intended{
      proposal["minimalSourceRelinkExactProgramDigest"]=json!(exact);
      proposal["minimalSourceRelinkAlphaEquivalent"]=json!(true);
      proposal["minimalSourceIdentityRelocations"]=json!(relocations);
      proposal["minimalSourceActualRelinkedProgramDigest"]=linked["programDigest"].clone();
      return Ok((revised,proposal,linked));
     }
    }
   }
   Err(error)if error.starts_with("E_RESOURCE")||error.starts_with("E_CANCELLED")=>return Err(error),
   _=>{}
  }
  // Changed precedence or an unavailable exact source span must not
  // masquerade as an equivalent token patch.
  (revised,proposal)=emit_program(snapshot,entry,original,program,false,c)?;
  proposal["sourceTokenPatchFallback"]=json!("exact source relinking did not reproduce intended semantic program");
  let linked=link(&revised,entry,memory,c)?;
  return Ok((revised,proposal,linked));
 }
 Ok((revised,proposal,first?))
}
/// Reify a program frozen by a separate source-disjoint transfer assessment.
/// The same original repository emitter and exact re-link checks govern the
/// candidate, including coordinated edits to independently localized helpers.
/// The original snapshot is kept intact; no generic source is installed.
/// Reference-directed causal synthesis shares the caller's exact native source
/// work grant. Reference rows remain separate from original authored tests.
pub(super) fn reference_directed_causal_plans(p:&Value,report:&Value,grant:&Value,memory:u64,b:&mut super::transfer_learning::Budget,c:&AtomicBool)->Result<Vec<Vec<Value>>,String>{
 if report["actualReferenceDirectedCausalFit"]!=true{return Err("E_EVIDENCE: original reference-directed causal fit required".into());}
 let mut plans=causal_repair_synthesis::derive_in_budget(p,report,grant,memory,b,c)?.into_iter().map(|m|vec![m]).collect::<Vec<_>>();if plans.is_empty(){plans.extend(causal_repair_synthesis::derive_joint_in_budget(p,report,grant,memory,b,c)?);}Ok(plans)
}
pub(super) fn materialize_verified_transfer(snapshot:&Value,entry:&Value,original:&Value,program:&Value,memory:u64,c:&AtomicBool)->Result<Value,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: verified transfer source materialization".into());}
 if original["state"]!="linked"||original["programDigest"]!=digest("control.engineering.source",&original["program"])?||original["entry"]!=*entry{return Err("E_EVIDENCE: exact original linked repository entry changed".into());}
 analysis::pure_closed(program)?;let intended=digest("control.engineering.source",program)?;
 if original["programDigest"]==intended{return Err("E_EVIDENCE: transferred source candidate is unchanged".into());}
 let (revised,proposal)=if entry["language"]=="rust"{
  match super::rust_source_frontier::materialize_frozen_candidate(snapshot,original,program,memory,c)?{Some(v)=>v,None=>match emit_interprocedural(snapshot,entry,original,program,memory,c)?{Some(v)=>v,None=>emit_program(snapshot,entry,original,program,true,c)?}}
 }else if matches!(entry["language"].as_str(),Some("typescript"|"c"|"cpp")){match super::typescript_repository::materialize_frozen_candidate(snapshot,original,program,memory,c)?{Some(v)=>v,None=>return Err("E_UNSUPPORTED: transferred foreign-language candidate cannot be reified through exact original source witness".into())}}else{match emit_interprocedural(snapshot,entry,original,program,memory,c)?{Some(v)=>v,None=>emit_program(snapshot,entry,original,program,true,c)?}};
 let (_,proposal,linked)=relink_candidate(snapshot,entry,original,program,revised,proposal,memory,c)?;
 let exact=linked["programDigest"]==intended;let alpha=if exact{Some((linked["program"].clone(),0))}else{alpha_relinked_program(original,&linked)?};
 let Some((relinked,relocations))=alpha else{return Err("E_EVIDENCE: transferred source did not preserve original callable correspondence".into());};
 let equal=digest("control.engineering.source",&relinked)?==intended;
 let proof=if equal{Value::Null}else{let proof=super::source_alias_proof::prove(program,&relinked,memory,c)?;if proof["state"]!="lexical-source-equivalent"{return Err("E_EVIDENCE: transferred original source does not reproduce the frozen candidate program".into());}proof};
 Ok(json!({"exactCandidateRelinked":equal,"lexicalAliasEquivalent":!equal,"lexicalAliasProof":proof,"exactDigestMatch":exact,"callableIdentityRelocations":relocations,"actualRelinkedProgramDigest":linked["programDigest"],"relinkedProgram":linked["program"],"sourceProposal":proposal,"originalSnapshotModified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let authored=q["repairFromOriginalAuthoredEvidence"]==true;let competition=super::repository_repair_competition::policy(q)?;let identity=pin(q)?;let mut state=if let Some(cursor)=q.get("checkpoint"){
  let s=&cursor["state"];if cursor["digest"]!=digest("control.repository.objective-repair.cursor",s)?||s["inputDigest"]!=identity{return Err("E_REVISION: original objective or source repair cursor changed".into());}s.clone()
 }else{json!({"schema":"asterion.control.objective-source-repair-cursor/1","inputDigest":identity,"phase":"probe","child":null,"at":0,"case":0,"entry":0,"rejected":0})};
 if authored{state["authoredMode"]=json!(true);}
 if c.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let held=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&state)?.saturating_mul(2));
 let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)}));};
 let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(available);
 match state["phase"].as_str().unwrap_or(""){
 "probe"=>{
  let mut request=json!({"snapshot":q["snapshot"],"entries":q["entries"],"probeObjective":q["probeObjective"],"grant":grant});
  if authored{request["includeRepositoryAuthoredEvidence"]=json!(true);request["sourceDerivedStructuralProbes"]=json!(true);request["targetedObjectiveProbes"]=json!(true);}
  if authored && competition.0 && q.get("comparePlausibleRepairs").is_some(){request["sourceAuthoredFitOnly"]=json!(true);}
  if !state["child"].is_null(){request["checkpoint"]=state["child"].clone();}
  let result=repository_probes::run(&request,c)?;
  if result["complete"]!=true{state["child"]=result["checkpoint"].clone();let mut b=result["blocker"].clone();super::include_parent_memory(&mut b,held);return suspended(&state,b);}
  state["report"]=result;state["child"]=Value::Null;
  let source_entries=state["report"]["sourceEntries"].as_array().ok_or("E_SOURCE: original probe entries")?;
  if authored{for entry in source_entries{super::repository_authored_repair::validate(entry)?;}}
  let candidates=source_entries.iter().enumerate().filter(|(_,r)|if authored{super::repository_authored_repair::contradicted(r)}else{r["objectiveAssessments"].as_array().into_iter().flatten().any(|a|a["observedContradictions"].as_u64().unwrap_or(0)>0)}).map(|(i,_)|i).collect::<Vec<_>>();
  if candidates.is_empty(){return finish(&state,"objective-repair-not-supported",json!({"reason":if authored{"no qualified exact original authored return assertion contradicts observed source behavior"}else{"no original source contradiction to a covered explicit condition"}}));}
  state["contradictedEntries"]=json!(candidates);state["rankAt"]=json!(0);state["targetRanks"]=json!([]);state["phase"]=json!("rank-target");return suspended(&state,Value::Null);
 },
 "rank-target"=>{
  let at=state["rankAt"].as_u64().unwrap_or(0)as usize;
  let candidates=state["contradictedEntries"].as_array().ok_or("E_CHECKPOINT: contradicted source entries")?;
  if at>=candidates.len(){
   let ranks=state["targetRanks"].as_array().ok_or("E_CHECKPOINT: original repair target ranking")?;
   let Some(selected)=ranks.iter().min_by_key(|row|row["reachedOwnedSymbols"].as_u64().unwrap_or(u64::MAX))else{return finish(&state,"objective-repair-not-supported",json!({"reason":"no contradicted source could be linked"}));};
   state["target"]=selected["entryIndex"].clone();state["phase"]=json!("link");return suspended(&state,Value::Null);
  }
  let index=candidates[at].as_u64().unwrap_or(0)as usize;let entry=&state["report"]["sourceEntries"][index]["entry"];
  let original=match link(&q["snapshot"],entry,available,c){Ok(v)=>v,Err(error)if error.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error})),Err(error)if error.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(error)=>return finish(&state,"objective-repair-not-supported",json!({"reason":"original contradicted source cannot be re-linked","detail":error}))};
  let reached=original["resolvedSymbols"].as_array().map_or(usize::MAX,Vec::len);
  state["targetRanks"].as_array_mut().ok_or("E_CHECKPOINT: target ranking")?.push(json!({"entryIndex":index,"reachedOwnedSymbols":reached,"sourceClosureDigest":original["closureDigest"],"rootCauseEstablished":false}));
  state["rankAt"]=json!(at+1);return suspended(&state,Value::Null);
 },
 "link"=>{
  let target=state["target"].as_u64().unwrap_or(0)as usize;let entry=&state["report"]["sourceEntries"][target]["entry"];
  let original=match link(&q["snapshot"],entry,available,c){Ok(v)=>v,Err(error)if error.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error})),Err(error)if error.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(error)=>return finish(&state,"objective-repair-not-supported",json!({"reason":"original target cannot be re-linked","detail":error}))};
  if original["programDigest"]!=state["report"]["sourceEntries"][target]["identity"]["programDigest"]{return Err("E_REVISION: original probed program identity changed".into());}
  // Multiple contradicted public roots may need distinct coordinated source
  // revisions rather than a single entry's mutation frontier. Freeze exact
  // root-derived source transactions and use the same whole-repository
  // renewable assessment phases before any isolated proposal is returned.
  if state["jointOriginalRootsTried"]!=true&&!(competition.0&&q.get("comparePlausibleRepairs").is_some())&&state["contradictedEntries"].as_array().is_some_and(|r|r.len()>1){
   let plans=match repository_joint_semantic_repair::derive(&q["snapshot"],&state["report"],&state["contradictedEntries"],&grant,available,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(e)if e.starts_with("E_INTEGRITY")=>return Err(e),Err(_)=>vec![]};state["jointOriginalRootsTried"]=json!(true);
   if !plans.is_empty(){state["frontier"]=json!(plans);state["seen"]=json!([]);state["depth"]=json!(1);state["at"]=json!(0);state["original"]=original;state["lazyJointRootStage"]=json!(true);state["phase"]=json!("candidate");return suspended(&state,Value::Null);}
  }
  // Compare actual source hypotheses before constructing a potentially
  // expensive global IR frontier. Only the compact source descriptors are
  // retained. If the language or edit family is insufficient we fall back
  // to the existing full source/IR search instead of declaring failure.
  if competition.0&&q.get("comparePlausibleRepairs").is_some(){
   let plans=match super::typescript_repository::portable_source_plans(&q["snapshot"],&original,available,c){Ok(plans)=>plans,Err(e)if e.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":e})),Err(e)if e.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(e)=>return Err(e)};
   if !plans.is_empty(){state["frontier"]=json!(plans);state["seen"]=json!([]);state["depth"]=json!(1);state["original"]=original;state["lazySourceStage"]=json!(true);state["phase"]=json!("candidate");return suspended(&state,Value::Null);}
  }
  let (frontier,seen)=match seed_frontier(&original["program"],&original["originalEntryBinding"],&state["report"]["sourceEntries"][target],&q["snapshot"],&original,&grant,available,c){Ok(v)=>v,Err(error)if error.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error})),Err(error)if error.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(error)=>return Err(error)};state["frontier"]=json!(frontier);state["seen"]=json!(seen);state["depth"]=json!(1);state["original"]=original;state["phase"]=json!("candidate");return suspended(&state,Value::Null);
 },
 "expand-frontier"=>{
  let at=state["expandAt"].as_u64().unwrap_or(0)as usize;
  let parents=state["frontier"].as_array().ok_or("E_CHECKPOINT: source repair frontier")?.len();
  if at<parents{match expand_parent(&mut state,available,c){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":e})),Err(e)if e.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(e)=>return Err(e)}return suspended(&state,Value::Null);}
  if state["nextFrontier"].as_array().is_none_or(Vec::is_empty){
   return finish(&state,"objective-repair-frontier-exhausted",json!({"reason":"reachable typed source edit graph exhausted without satisfying prospective evidence","rejected":state["rejected"],"deduplicatedPrograms":state["seen"].as_array().map_or(0,Vec::len),"multiEditSearchRequired":false}));
  }
  state["frontier"]=state["nextFrontier"].take();state["nextFrontier"]=Value::Null;
  state["depth"]=json!(state["depth"].as_u64().unwrap_or(0)+1);state["at"]=json!(0);state["phase"]=json!("candidate");return suspended(&state,Value::Null);
 },
 "compare-source-repairs"=>{
  let(result,mut blocker)=super::repository_repair_competition::tick(&mut state,&grant,c)?;if let Some(result)=result{return Ok(result);}super::include_parent_memory(&mut blocker,held);return suspended(&state,blocker);
 },
 "candidate"=>{
  if super::repository_repair_competition::at_stop(&state){match super::repository_repair_competition::begin(&mut state,available,c){
   Ok(Some(result))=>return Ok(result),Ok(None)=>return suspended(&state,Value::Null),
   Err(error)if error.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error})),
   Err(error)if error.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(error)=>return Err(error),
  }}
  let at=state["at"].as_u64().unwrap_or(0)as usize;
  let Some(candidate)=state["frontier"].as_array().and_then(|r|r.get(at)).cloned()else{
   if state["lazyJointRootStage"]==true{state["lazyJointRootStage"]=json!(false);state["phase"]=json!("link");state["at"]=json!(0);state["frontier"]=Value::Null;return suspended(&state,Value::Null);}
   if state["lazySourceStage"]==true{
    let t=state["target"].as_u64().unwrap_or(0)as usize;let o=&state["original"];
    let (frontier,seen)=match seed_frontier(&o["program"],&o["originalEntryBinding"],&state["report"]["sourceEntries"][t],&q["snapshot"],o,&grant,available,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(e)if e.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":e})),Err(e)=>return Err(e)};
    state["frontier"]=json!(frontier);state["seen"]=json!(seen);state["lazySourceStage"]=json!(false);state["at"]=json!(0);return suspended(&state,Value::Null);
   }
   state["phase"]=json!("expand-frontier");state["expandAt"]=json!(0);state["nextFrontier"]=json!([]);return suspended(&state,Value::Null);
  };
  if state["lazyJointRootStage"]==true{
   let (revised,proposal)=repository_joint_semantic_repair::materialize_plan(&q["snapshot"],&candidate)?;let target=state["target"].as_u64().unwrap_or(0)as usize;let entry=&state["report"]["sourceEntries"][target]["entry"];
   let linked=match link(&revised,entry,available,c){Ok(v)=>v,Err(error)if error.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error})),Err(error)if error.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(error)=>{reject(&mut state,"joint-source-root-relink",json!({"error":error}));next_variant(&mut state);return suspended(&state,Value::Null);}};
   analysis::pure_closed(&linked["program"])?;let id=candidate["jointSourceEditDigest"].clone();if state["seen"].as_array().is_some_and(|s|s.contains(&id)){next_variant(&mut state);return suspended(&state,Value::Null);}state["seen"].as_array_mut().ok_or("E_CHECKPOINT: joint source plan identities")?.push(id);
   state["comparisonProgram"]=linked["program"].clone();state["proposal"]=proposal;state["revised"]=revised;state["candidateProgram"]=Value::Null;state["selectedEdit"]=candidate["jointOriginalSourceEdits"][0].clone();state["selectedEdits"]=candidate["jointOriginalSourceEdits"].clone();state["phase"]=json!("fit");state["case"]=json!(0);state["entry"]=json!(0);state["vm"]=Value::Null;state["assessment"]=json!([]);return suspended(&state,Value::Null);
  }
  if state["lazySourceStage"]==true{
   let (revised,proposal,linked)=match super::typescript_repository::portable_source_materialize(&q["snapshot"],&state["original"],&candidate,available,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":e})),Err(e)if e.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(e)=>{reject(&mut state,"lazy-original-source-relink",json!({"error":e}));next_variant(&mut state);return suspended(&state,Value::Null);}};
   analysis::pure_closed(&linked["program"])?;let id=linked["programDigest"].clone();if state["seen"].as_array().is_some_and(|s|s.contains(&id)){next_variant(&mut state);return suspended(&state,Value::Null);}state["seen"].as_array_mut().ok_or("E_CHECKPOINT: source hypothesis identities")?.push(id);
   state["comparisonProgram"]=linked["program"].clone();state["proposal"]=proposal;state["revised"]=revised;state["candidateProgram"]=Value::Null;state["selectedEdit"]=candidate["lazyOriginalSourceTokens"][0].clone();state["selectedEdits"]=candidate["lazyOriginalSourceTokens"].clone();state["phase"]=json!("fit");state["case"]=json!(0);state["entry"]=json!(0);state["vm"]=Value::Null;state["assessment"]=json!([]);return suspended(&state,Value::Null);
  }
  let edits=candidate["edits"].clone();let edit=edits.as_array().and_then(|r|r.last()).ok_or("E_CHECKPOINT: empty repair edit sequence")?.clone();
  let program=materialize(&state["original"]["program"],&edits)?;
  if candidate["programDigest"]!=digest("control.objective.repair.program",&program)?{return Err("E_CHECKPOINT: source repair candidate digest mismatch".into());}
  let target=state["target"].as_u64().unwrap_or(0)as usize;let entry=state["report"]["sourceEntries"][target]["entry"].clone();
  let (revised,proposal)=match super::python_source::materialize_source_token_witness(&q["snapshot"],&state["original"],&program,&edits).and_then(|witness|match witness{
   Some(v)=>Ok(v),None=>super::rust_source_frontier::materialize(&q["snapshot"],&state["original"],&program,&edits,available,c).and_then(|rust_witness|match rust_witness{
    Some(v)=>Ok(v),None=>super::typescript_repository::materialize(&q["snapshot"],&state["original"],&program,&edits,available,c).and_then(|ts|match ts{Some(v)=>Ok(v),None=>emit_interprocedural(&q["snapshot"],&entry,&state["original"],&program,available,c).and_then(|r|match r{Some(v)=>Ok(v),None=>emit_program(&q["snapshot"],&entry,&state["original"],&program,true,c)})})
   })
  }){Ok(v)=>v,Err(error)if error.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error})),Err(error)if error.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(error)=>{reject(&mut state,"source-emission",json!({"error":error,"edit":edit}));next_variant(&mut state);return suspended(&state,Value::Null);}};
  let (revised,proposal,linked)=match relink_candidate(&q["snapshot"],&entry,&state["original"],&program,revised,proposal,available,c){Ok(v)=>v,Err(error)if error.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error})),Err(error)if error.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(error)=>{reject(&mut state,"source-relink",json!({"error":error,"edit":edit}));next_variant(&mut state);return suspended(&state,Value::Null);}};
  analysis::pure_closed(&linked["program"])?;
  if linked["programDigest"]==state["original"]["programDigest"]{reject(&mut state,"source-relink",json!({"error":"re-linked original program did not change","edit":edit}));next_variant(&mut state);return suspended(&state,Value::Null);}
  if competition.0{state["comparisonProgram"]=linked["program"].clone();}
  state["proposal"]=proposal;state["revised"]=revised;state["candidateProgram"]=Value::Null;state["selectedEdit"]=edit;state["selectedEdits"]=edits;state["phase"]=json!("fit");state["case"]=json!(0);state["entry"]=json!(0);state["vm"]=Value::Null;state["assessment"]=json!([]);return suspended(&state,Value::Null);
 },
 "fit"|"selection"|"final"=>{
  // Retain candidate observations across VM cases within the same renewable
  // grant. A checkpoint is emitted only at a partition/entry boundary, an
  // interruption, exhaustion, or a candidate rejection. No final case is
  // replayed before the selection phase has already completed.
  let mut left=q["grant"]["steps"].as_u64().unwrap_or(4096);
  let mut primitive=q["grant"]["primitiveWork"].as_u64().unwrap_or(1_000_000);
  let parent=resident_bytes(q)?.saturating_mul(2);
  while left>0&&primitive>0{
  if c.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
  let held=parent.saturating_add(resident_bytes(&state)?.saturating_mul(2));
  let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)}));};
  let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));
  grant["memoryBytes"]=json!(available);grant["steps"]=json!(left);grant["primitiveWork"]=json!(primitive);
  let phase=state["phase"].as_str().unwrap().to_owned();let target=state["target"].as_u64().unwrap_or(0)as usize;let entry=state["entry"].as_u64().unwrap_or(0)as usize;
  let entries=state["report"]["sourceEntries"].as_array().ok_or("E_SOURCE: original probe entry report")?;
  if entry>=entries.len(){
   if phase!="final"{
    state["phase"]=json!(if phase=="fit"{"selection"}else{"final"});
    state["entry"]=json!(0);state["case"]=json!(0);state["candidateProgram"]=Value::Null;
    return suspended(&state,Value::Null);
   }
   let rows=state["assessment"].as_array().ok_or("E_CHECKPOINT: repaired source assessment")?;
   let failures=rows.iter().filter(|r|r["phase"]=="final"&&r["matched"]==false&&r["required"]==true).count();
   let unknown=rows.iter().filter(|r|r["phase"]=="final"&&r["matched"]==false&&r["required"]==false).count();
   let unexplored=entries.iter().filter(|row|row["status"]!="observed").count();
   let limited_authored=entries.iter().any(|e|e["sourceDerivedStructureEvidence"]["strategy"]=="original-source-authored-fit-before-counterfactuals");
   let status=if !limited_authored&&failures==0&&unknown==0&&unexplored==0{"objective-derived-isolated-repair-proposed"}else{"objective-derived-isolated-repair-needs-evidence"};
   let final_result=finish(&state,status,json!({"prospectiveCases":rows,"fitRestrictedToExistingAuthoredObservations":limited_authored,"explicitOrPreservationFailures":failures,"unresolvedDownstreamBehaviorChanges":unknown,"unexploredOriginalEntries":unexplored,"candidateFrozenBeforeFinalReplay":true,"selectedEditCount":state["selectedEdits"].as_array().map_or(0,Vec::len),"searchedEditBreadth":state["depth"],"deduplicatedPrograms":state["seen"].as_array().map_or(0,Vec::len),"originalSourceNotPublished":true,"originalContradictedEntries":state["contradictedEntries"],"targetRankingHypotheses":state["targetRanks"],"assessmentOrigin":if authored{"exact original repository-authored return assertions used for source candidate selection; final same authored assertions replayed; non-authored behavior changes are unresolved, not automatically incorrect; independent host testing still required"}else{"original declared condition coverage allocated before source execution; actual target and dependent fit/selection assessed before freezing; final prospective replay from the same original objective and source, not independent source tests"}}))?;
   if failures==0&&super::repository_repair_competition::viable(&mut state,final_result.clone(),competition,unknown,q.get("comparePlausibleRepairs").is_some())?{next_variant(&mut state);return suspended(&state,Value::Null);}return Ok(final_result);
  }
  let original=&entries[entry];let cases=original["cases"].as_array().ok_or("E_SOURCE: original probe case list")?;
  let at=state["case"].as_u64().unwrap_or(0)as usize;
  let next=cases.iter().enumerate().skip(at).find(|(_,row)|{
   if authored{
    if super::repository_authored_repair::qualified(row){return phase=="fit"||phase=="final";}
    if row.get("repositoryAuthoredEvidence").is_some()||super::repository_authored_repair::input_covered(row,original){return false;}
    // Explicit objective conditions remain mandatory when present, while
    // unspecified observed behavior is inspected after candidate freezing.
    if phase=="final"{return true;}if row["objectiveAssessment"].as_array().is_none_or(Vec::is_empty){return false;}
   }
   if phase=="fit"{row["partition"]=="fit"||row["partition"]=="finite-domain-probe"}else if phase=="selection"{row["partition"]=="candidate-selection"}else{entry!=target||row["partition"]=="final-evaluation"||row["partition"]=="finite-domain-probe"}
  });
  let Some((at,row))=next else{
   state["entry"]=json!(entry+1);state["case"]=json!(0);state["candidateProgram"]=Value::Null;
   return suspended(&state,Value::Null);
  };
  let row=row.clone();let authored_expectation=authored&&super::repository_authored_repair::qualified(&row);
  let expected_value=if authored_expectation{super::repository_authored_repair::expected(&row).map(|v|(v,false))}else{expected(&row)?};
  let Some((wanted,explicit))=expected_value else{state["case"]=json!(at+1);left-=1;continue;};
  let original_entry=original["entry"].clone();
  if state["candidateProgram"].is_null(){
   let linked=match link(&state["revised"],&original_entry,available,c){Ok(v)=>v,Err(error)if error.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error})),Err(error)if error.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(error)=>{
    if phase!="final"{reject(&mut state,&phase,json!({"reason":"candidate source entry failed re-link","entry":original_entry,"detail":error}));next_variant(&mut state);return suspended(&state,Value::Null);}
    return finish(&state,"objective-derived-isolated-repair-needs-evidence",json!({"reason":"a downstream source entry could not be re-linked","entry":original_entry,"detail":error}));
   }};
   analysis::pure_closed(&linked["program"])?;state["candidateProgram"]=linked["program"].clone();return suspended(&state,Value::Null);
  }
  if state["vm"].is_null(){state["vm"]=continuation::start(&state["candidateProgram"],&row["input"])?;state["case"]=json!(at);left-=1;continue;}
  let result=continuation::resume(&state["vm"],&grant,c)?;
  left=left.saturating_sub(result["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0).max(1));
  primitive=primitive.saturating_sub(result["receipt"]["nativeWorkThisGrant"].as_u64().unwrap_or(0));
  if result["state"]=="suspended"{state["vm"]=result["checkpoint"].clone();let mut b=result["blocker"].clone();super::include_parent_memory(&mut b,held);return suspended(&state,b);}
  let matched=if authored_expectation{super::repository_authored_repair::matches(&row,&result)==Some(true)}else{result["state"]=="completed"&&result["result"]==wanted};
  state["assessment"].as_array_mut().ok_or("E_CHECKPOINT: candidate source observations")?.push(json!({"phase":phase,"entry":original_entry,"originalProbeId":row["id"],"inputPartition":row["partition"],"expected":wanted,"observed":result["result"],"observedExecutionState":result["state"],"matched":matched,"explicitObjectiveExpectation":explicit,"originalRepositoryAuthoredExpectation":authored_expectation,"required":if authored{authored_expectation||explicit}else{entry==target||explicit},"sourceProgramDigest":result["receipt"]["sourceProgramDigest"]}));
  state["vm"]=Value::Null;state["case"]=json!(at+1);
  if phase!="final"&&!matched{reject(&mut state,&phase,json!({"probeId":row["id"],"input":row["input"],"expected":wanted,"observed":result["result"],"vmState":result["state"]}));next_variant(&mut state);return suspended(&state,Value::Null);}
  }
  suspended(&state,Value::Null)
 },
 _=>Err("E_CHECKPOINT: original objective repair phase".into())
 }
}

#[cfg(test)]mod source_alpha_relocation_tests{
 use super::*;
 #[test]fn exact_callable_signature_and_path_map_only_relocated_function_identities(){
  let original=json!({"resolvedSymbols":[{"path":"Gate.java","type":"Gate","symbol":"main","parameterTypes":["String"],"returnType":"String","qualifiedSymbol":"old_main"},{"path":"Gate.java","type":"Gate","symbol":"helper","parameterTypes":["String"],"returnType":"String","qualifiedSymbol":"old_helper"}]});
  let mut linked=json!({"resolvedSymbols":[{"path":"Gate.java","type":"Gate","symbol":"main","parameterTypes":["String"],"returnType":"String","qualifiedSymbol":"new_main"},{"path":"Gate.java","type":"Gate","symbol":"helper","parameterTypes":["String"],"returnType":"String","qualifiedSymbol":"new_helper"}],"program":{"body":{"op":"call","name":"new_main","args":[]},"functions":{"new_main":{"parameters":["arg0"],"body":{"op":"call","name":"new_helper","args":[{"op":"var","name":"arg0"}]}},"new_helper":{"parameters":["arg0"],"body":{"op":"var","name":"arg0"}}}}});
  let (canonical,count)=alpha_relinked_program(&original,&linked).unwrap().unwrap();assert_eq!(count,2);assert_eq!(canonical["body"]["name"],"old_main");assert_eq!(canonical["functions"]["old_main"]["body"]["name"],"old_helper");
  linked["resolvedSymbols"][1]["returnType"]=json!("boolean");assert!(alpha_relinked_program(&original,&linked).unwrap().is_none());
 }
}

#[cfg(test)]mod objective_construction_tests{
 use super::*;
 #[test]fn source_objective_derives_a_composite_typed_program_not_present_in_original(){
  let program=json!({"body":{"op":"call","name":"root","args":[]},"functions":{"root":{"parameters":["arg0","arg1"],"body":{"op":"var","name":"arg1"}}}});
  let binding=json!({"returnType":"String","parameters":[{"name":"prefix","type":"String"},{"name":"suffix","type":"String"}]});
  let expression=json!({"op":"concat","shape":{"kind":"string"},"parts":[{"op":"input-field","path":["prefix"],"shape":{"kind":"string"}},{"op":"literal","value":"/","shape":{"kind":"string"}},{"op":"input-field","path":["suffix"],"shape":{"kind":"string"}}]});
  let report=json!({"objectiveAssessments":[{"contract":{"id":"original","contract":{"conditions":[],"expectedOutputExpression":expression}}}]});
  let candidate=composed_output_mutation(&program,&binding,&report).unwrap();
  assert_eq!(candidate["sourceNodeOperation"],"original-objective-expression-construction");
  assert_eq!(candidate["after"],json!({"op":"concat","args":[{"op":"concat","args":[{"op":"var","name":"arg0"},{"op":"const","value":"/"}]},{"op":"var","name":"arg1"}]}));
 }
}

#[cfg(test)]mod guarded_construction_tests{
 use super::*;
 #[test]fn integer_order_refutes_transitive_and_boundary_conflicts_without_inventing_precedence(){
  let shape=json!({"kind":"integer","minimum":-2147483648i64,"maximum":2147483647i64});
  let field=|a:&str,op:&str,b:&str|json!({"path":[a],"operator":op,"valueExpression":{"op":"input-field","path":[b],"shape":shape}});
  let constant=|a:&str,op:&str,b:i64|json!({"path":[a],"operator":op,"value":b});
  assert!(mutually_exclusive(&[field("a","lt","b"),field("b","le","c")],&[field("c","le","a")]));
  assert!(mutually_exclusive(&[field("a","le","b"),field("b","le","a")],&[field("a","ne","b")]));
  assert!(mutually_exclusive(&[constant("a","lt",i64::MIN)],&[constant("a","ge",i64::MIN)]));
  assert!(mutually_exclusive(&[constant("a","gt",i64::MAX)],&[constant("a","le",i64::MAX)]));
  assert!(!mutually_exclusive(&[field("a","le","b")],&[field("b","le","a")]));
  assert!(!mutually_exclusive(&[field("a","lt","b")],&[field("b","gt","a")]));
  let projection=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"java","shape":{"kind":"record","fields":{"requested":shape,"limit":shape},"additional":false}});
  let entry=json!({"symbol":"classify","discoveredSourceRoleTokens":["capacity","disposition"]});
  let rules=super::super::repository_probe_objective::derive("The capacity disposition must return \"under\" when requested is less than limit. The capacity disposition must return \"over\" when requested is greater than limit. The capacity disposition must return \"exact\" when requested is equal to limit.",&entry,&projection).unwrap();
  assert_eq!(rules.len(),3);
  let report=json!({"objectiveAssessments":rules.iter().map(|r|json!({"contract":r})).collect::<Vec<_>>()});
  let program=json!({"body":{"op":"call","name":"root","args":[]},"functions":{"root":{"parameters":["arg0","arg1"],"body":{"op":"const","value":"exact"}}}});
  let binding=json!({"returnType":"String","parameters":[{"name":"requested","type":"int"},{"name":"limit","type":"int"}]});
  assert!(guarded_output_mutation(&program,&binding,&report).is_some());
 }
 #[test]fn exact_relational_guard_refutation_and_original_fallback_construction(){
  let shape=json!({"kind":"string"});let projection=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"java","shape":{"kind":"record","fields":{"base":shape,"local":shape,"remote":shape},"additional":false}});
  let entry=json!({"symbol":"resolve","discoveredSourceRoleTokens":["version","merge"]});
  let rules=super::super::repository_probe_objective::derive("The version merge must return remote when local is equal to base and remote is not equal to base. The version merge must return local when local is equal to remote.",&entry,&projection).unwrap();
  assert_eq!(rules.len(),2);assert!(mutually_exclusive(rules[0]["contract"]["conditions"].as_array().unwrap(),rules[1]["contract"]["conditions"].as_array().unwrap()));
  let report=json!({"objectiveAssessments":rules.iter().map(|r|json!({"contract":r})).collect::<Vec<_>>()});
  let program=json!({"body":{"op":"call","name":"root","args":[]},"functions":{"root":{"parameters":["arg0","arg1","arg2"],"body":{"op":"var","name":"arg1"}}}});
  let binding=json!({"returnType":"String","parameters":[{"name":"base","type":"String"},{"name":"local","type":"String"},{"name":"remote","type":"String"}]});
  let candidate=guarded_output_mutation(&program,&binding,&report).unwrap();assert_eq!(candidate["sourceNodeOperation"],"original-objective-guarded-construction");assert_eq!(candidate["after"]["else"]["else"],program["functions"]["root"]["body"]);
  let mut conflict=report.clone();conflict["objectiveAssessments"][1]["contract"]["contract"]["conditions"]=rules[0]["contract"]["conditions"].clone();
  assert!(guarded_output_mutation(&program,&binding,&conflict).is_none());
 }
}
