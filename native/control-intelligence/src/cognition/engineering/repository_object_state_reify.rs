//! Construct original receiver-state source repairs from independently
//! established transition equations and exact AST assignment/control-flow
//! ownership. The original source candidate must subsequently be reopened
//! and evaluated across both earlier and fresh reachable source states.
use super::*;
fn python_value(v:&Value)->Option<String>{match v{Value::Null=>Some("None".into()),Value::Bool(b)=>Some(if *b{"True"}else{"False"}.into()),Value::Number(n)=>Some(n.to_string()),Value::String(s)=>Some(quote(s)),Value::Array(a)=>Some(format!("[{}]",a.iter().map(python_value).collect::<Option<Vec<_>>>()?.join(", "))),Value::Object(o)=>Some(format!("{{{}}}",o.iter().map(|(k,v)|Some(format!("{}: {}",quote(k),python_value(v)?))).collect::<Option<Vec<_>>>()?.join(", ")))}}
fn expression(row:&Value,m:&Method,class:&Class)->Option<String>{match row["kind"].as_str()?{"literal"=>python_value(row.get("value")?),"argument"=>row["name"].as_str().filter(|n|m.arguments.iter().any(|a|a==*n)).map(str::to_owned),"member"=>row["name"].as_str().filter(|n|class.members.contains_key(*n)).map(|n|format!("{}.{n}",m.receiver)),_=>None}}
fn condition(rule:&Value,m:&Method,class:&Class)->Option<String>{let scope=rule.get("condition")?;let e=state_contracts::generalized::python_guard(&scope["guard"],class,m,&BTreeMap::new(),false)?;Some(if scope["negated"]==true{format!("not ({e})")}else{e})}
fn assignment_rhs(rule:&Value,m:&Method,class:&Class,observed:&[&Value])->Option<String>{
 let member=rule["member"].as_str()?;let field=format!("{}.{member}",m.receiver);
 match rule["operation"].as_str()?{
  "derived-expression"=>state_contracts::generalized::python_expression(&rule["expression"],class,m,&BTreeMap::new(),false,0),"assign"=>expression(&rule["operand"],m,class),"add"=>Some(format!("{field} + ({})",expression(&rule["operand"],m,class)?)),"subtract"=>Some(format!("{field} - ({})",expression(&rule["operand"],m,class)?)),"unchanged"=>Some(field.clone()),
  "append" if observed.iter().filter_map(|r|r["actualOriginalPreState"].get(member)).all(Value::is_array)=>Some(format!("{field} + [({})]",expression(&rule["operand"],m,class)?)),
  "clear"=>{let mut types=observed.iter().filter_map(|r|r["actualOriginalPreState"].get(member)).map(|v|if v.is_array(){"array"}else if v.is_object(){"object"}else if v.is_string(){"string"}else{"unknown"}).collect::<BTreeSet<_>>();if types.len()!=1{return None;}match types.pop_first()?{"array"=>Some("[]".into()),"object"=>Some("{}".into()),"string"=>Some("\"\"".into()),_=>None}},
  _=>None
 }
}
fn receiver_write(node:&Value,m:&Method,member:&str)->bool{
 match k(node){
  "Assign"=>node["targets"].as_array().is_some_and(|targets|targets.len()==1&&attr(&targets[0],&m.receiver)==Some(member)),
  "AnnAssign"|"AugAssign"=>attr(&node["target"],&m.receiver)==Some(member),
  "Expr"=>{let call=&node["value"];k(call)=="Call"&&k(&call["func"])=="Attribute"&&attr(&call["func"]["value"],&m.receiver)==Some(member)&&matches!(call["func"]["attr"].as_str(),Some("append"|"extend"|"remove"|"clear"|"pop"|"update"|"insert"))},
  _=>false
 }
}
fn has_write(nodes:&Value,m:&Method,member:&str)->bool{let mut yes=false;walk(nodes,&mut |n|yes|=receiver_write(n,m,member));yes}
fn exact_edit(module:&Module,node:&Value,after:String,reason:Value)->Option<SourceEdit>{let(start,end)=span(&module.source,node)?;let before=module.source.get(start..end)?.to_owned();if before==after||before.trim().is_empty(){return None;}Some(SourceEdit{path:module.path.clone(),start,end,before,after,reason})}
fn reason(rule:&Value,class:&Class,m:&Method,observed:usize,kind:&str)->Value{json!({"kind":kind,"actualOriginalClass":class.reference.name,"actualOriginalMethod":m.symbol,"actualOriginalSourceStateMember":rule["member"],"actualIndependentStateRelation":rule,"actualStateRelationContradictionsObserved":observed,"actualNativeSourceExecutionStillRequired":true})}
fn fresh_local(module:&Module,m:&Method,role:&str)->String{
 let mut name=format!("_asterion_contract_{}_{}",m.symbol,role);while module.source.contains(&name){name.push('_');}name
}
fn standalone_indent(source:&str,at:usize)->Option<&str>{
 let line_start=source.get(..at)?.rfind('\n').map_or(0,|i|i+1);let indent=source.get(line_start..at)?;
 indent.chars().all(|c|c==' '||c=='\t').then_some(indent)
}
fn definitely_exits(node:&Value)->bool{
 if matches!(k(node),"Return"|"Raise"){return true;}
 if k(node)=="If"{let branch=|name:&str|node[name].as_array().and_then(|a|a.last()).is_some_and(definitely_exits);return branch("body")&&branch("orelse");}
 false
}
fn normal_exit_sites(module:&Module,m:&Method)->Option<(Vec<usize>,Option<usize>,String)>{
 let body=m.definition["body"].as_array()?;let first=body.first()?;let first_at=span(&module.source,first)?.0;let body_indent=standalone_indent(&module.source,first_at)?.to_owned();
 // Return inside a finally/with or nested callable has different exact
 // unwind semantics. Never add a guessed normal-exit mutation there.
 let mut unresolved=false;walk(&m.definition["body"],&mut |n|{if matches!(k(n),"Try"|"TryStar"|"With"|"AsyncWith"|"Yield"|"YieldFrom"|"FunctionDef"|"AsyncFunctionDef"|"Lambda"|"ClassDef"){unresolved=true;}});
 if unresolved{return None;}
 let mut returns=vec![];walk(&m.definition["body"],&mut |n|{if k(n)=="Return"{if let Some((at,_))=span(&module.source,n){returns.push(at);}}});returns.sort_unstable();returns.dedup();
 if returns.iter().any(|at|standalone_indent(&module.source,*at).is_none()){return None;}
 let last=body.last()?;let fallthrough=if definitely_exits(last){None}else{
  let (_,end)=span(&module.source,last)?;Some(module.source.get(end..)?.find('\n').map_or(module.source.len(),|i|end+i+1))
 };
 Some((returns,fallthrough,body_indent))
}
fn scalar_before_member(class:&Class,member:&str,rows:&[&Value])->bool{
 let admitted=class.members.get(member).and_then(|r|r.shape.as_ref()).is_some_and(|s|matches!(s["kind"].as_str(),Some("integer"|"unsignedInteger"|"number"|"boolean"|"string"|"null")));
 admitted||{let values=rows.iter().filter_map(|r|r["actualOriginalPreState"].get(member)).collect::<Vec<_>>();!values.is_empty()&&values.iter().all(|v|!v.is_array()&&!v.is_object())}
}
/// Independently derive a missing receiver-state effect at every actual
/// normal source exit. Entry-side values/guards are captured before any
/// mutation; after-state relations are evaluated only after original
/// effects. The edit is one exact source transaction preserving all
/// intervening bytes and original normal/exception control boundaries.
fn exit_reification(rule:&Value,class:&Class,m:&Method,module:&Module,rows:&[&Value],conflicts:usize,attribute_projection:bool)->Option<SourceEdit>{
 let member=rule["member"].as_str()?;let operation=rule["operation"].as_str()?;
 let membership=operation=="derived-membership";if !class.members.contains_key(member)||!rule["constructive"].as_bool().unwrap_or(false)&&!membership{return None;}
 if membership&&!rows.iter().filter(|r|r["actualOriginalStateTransitionContractAssessments"].as_array().into_iter().flatten().any(|a|a["contractId"]==rule["id"]&&a["active"]==true)).all(|r|r["actualOriginalPostState"][member].is_array()){return None;}
 let mut direct=false;walk(&m.definition["body"],&mut |node|direct|=receiver_write(node,m,member));
 let derived=operation=="derived-expression"||membership;
 if direct&&!derived{return None;}
 // Missing writes and cross-member final invariants are not inferred from
 // a failed execution alone. An original constructive relation and actual
 // contradiction are already required by the caller.
 if rows.is_empty(){return None;}
 let (returns,fallthrough,body_indent)=normal_exit_sites(module,m)?;
 if returns.is_empty()&&fallthrough.is_none(){return None;}
 let local_suffix=format!("{}_{}",member,rule["id"].as_str().unwrap_or("derived").chars().take(8).collect::<String>());let mut captures=BTreeMap::new();let mut entry=vec![];let mut after_deps=BTreeSet::new();let expr=&rule["expression"];
 let rhs=if derived{
  state_contracts::generalized::after_dependencies(expr,&mut after_deps);
  if after_deps.is_empty(){
   let expected=state_contracts::generalized::python_expression(expr,class,m,&BTreeMap::new(),attribute_projection,0)?;
   let local=fresh_local(module,m,&format!("expected_{local_suffix}"));entry.push(format!("{local} = ({expected})"));local
  }else{
   let mut before=BTreeSet::new();state_contracts::generalized::before_dependencies(expr,&mut before);
   for (i,key) in before.iter().enumerate(){if !scalar_before_member(class,key,rows){return None;}let local=fresh_local(module,m,&format!("prior_{local_suffix}_{i}"));entry.push(format!("{local} = {}.{key}",m.receiver));captures.insert(key.clone(),local);}
   state_contracts::generalized::python_expression(expr,class,m,&captures,attribute_projection,0)?
  }
 }else{
  let missing_collection_update=matches!(operation,"append"|"remove-one"|"clear")&&rows.iter().all(|r|r["actualOriginalPreState"].get(member)==r["actualOriginalPostState"].get(member))&&rows.iter().all(|r|r["actualOriginalPreState"][member].is_array()||operation=="clear"&&r["actualOriginalPreState"][member].is_object());
  let expected=if missing_collection_update&&operation=="clear"{"None".to_owned()}else if missing_collection_update{expression(&rule["operand"],m,class)?}else if operation=="remove-one"{
   let argument=expression(&rule["operand"],m,class)?;let field=format!("{}.{}",m.receiver,member);
   // Exact one-occurrence removal requires source-stated presence and the
   // original collection operation. No guessed duplicate count.
   if !rows.iter().all(|r|r["actualOriginalPreState"][member].is_array()){return None;}
   format!("{field}[:{field}.index({argument})] + {field}[{field}.index({argument}) + 1:]")
  }else{assignment_rhs(rule,m,class,rows)?};
  let local=fresh_local(module,m,&format!("expected_{local_suffix}"));entry.push(format!("{local} = ({expected})"));local
 };
 let guard=if let Some(scope)=rule.get("condition"){
  let direct=state_contracts::generalized::python_guard(&scope["guard"],class,m,&BTreeMap::new(),attribute_projection)?;
  let text=if scope["negated"]==true{format!("not ({direct})")}else{direct};
  let local=fresh_local(module,m,&format!("guard_{local_suffix}"));entry.insert(0,format!("{local} = ({text})"));Some(local)
 }else{None};
 // A conditional before-value must only be evaluated when admitted. This
 // avoids introducing an exception on an originally unrelated branch.
 if let Some(guard)=&guard{if entry.len()>1{
  let condition=entry.remove(0);let unit=if body_indent.contains('\t'){"\t"}else{"    "};let values=entry.drain(..).map(|row|format!("{unit}{row}")).collect::<Vec<_>>();entry.push(condition);entry.push(format!("if {guard}:"));entry.extend(values);
 }}
 let collection_effect=!derived&&matches!(operation,"append"|"remove-one"|"clear")&&rows.iter().all(|r|r["actualOriginalPreState"].get(member)==r["actualOriginalPostState"].get(member))&&rows.iter().all(|r|r["actualOriginalPreState"][member].is_array()||operation=="clear"&&r["actualOriginalPreState"][member].is_object());
 let statement=if collection_effect{let action=match operation{"append"=>"append","remove-one"=>"remove","clear"=>"clear",_=>return None};format!("{}.{}.{action}({})",m.receiver,member,if operation=="clear"{String::new()}else{rhs.clone()})}else{format!("{}.{} = ({rhs})",m.receiver,member)};
 let make_exit=|indent:&str|->String{let unit=if indent.contains('\t'){"\t"}else{"    "};if membership{
  let field=format!("{}.{}",m.receiver,member);let present=rule["membership"]=="present";
  let predicate=format!("({rhs}) {} {field}",if present{"not in"}else{"in"});
  let condition=if let Some(guard)=&guard{format!("({guard}) and ({predicate})")}else{predicate};
  let effect=if present{format!("{field}.append({rhs})")}else{let item=fresh_local(module,m,"membership_item");format!("{field}[:] = [{item} for {item} in {field} if {item} != ({rhs})]")};
  format!("if {condition}:\n{indent}{unit}{effect}")
 }else if let Some(guard)=&guard{format!("if {guard}:\n{indent}{unit}{statement}")}else{statement.clone()}};
 let body=m.definition["body"].as_array()?;let first=body.first()?;let skip_doc=m.docstring.is_some()&&k(first)=="Expr";let first_executable=body.get(usize::from(skip_doc));
 let mut edits=BTreeMap::<usize,Vec<(usize,String)>>::new();
 if !entry.is_empty(){
  if let Some(node)=first_executable{let at=span(&module.source,node)?.0;let indent=standalone_indent(&module.source,at)?;edits.entry(at).or_default().push((0,format!("{}\n{indent}",entry.join(&format!("\n{indent}")))));}
  else if let Some(at)=fallthrough{let prefix=if at==module.source.len()&&!module.source.ends_with('\n'){"\n"}else{""};edits.entry(at).or_default().push((0,format!("{prefix}{body_indent}{}\n",entry.join(&format!("\n{body_indent}")))));}
  else{return None;}
 }
 for at in returns{let indent=standalone_indent(&module.source,at)?;edits.entry(at).or_default().push((1,format!("{}\n{indent}",make_exit(indent))));}
 if let Some(at)=fallthrough{let has_entry=edits.get(&at).is_some_and(|r|r.iter().any(|(priority,_)|*priority==0));let prefix=if at==module.source.len()&&!module.source.ends_with('\n')&&!has_entry{"\n"}else{""};edits.entry(at).or_default().push((1,format!("{prefix}{body_indent}{}\n",make_exit(&body_indent))));}
 let start=*edits.keys().next()?;let end=*edits.keys().next_back()?;let before=module.source.get(start..end)?.to_owned();let mut after=before.clone();
 let primitive=edits.iter().flat_map(|(at,rows)|rows.iter().map(move |(priority,text)|json!({"startByte":at,"endByte":at,"before":"","after":text,"actualInsertionPhase":priority}))).collect::<Vec<_>>();
 for(at,mut values)in edits.into_iter().rev(){values.sort_by_key(|r|r.0);let text=values.into_iter().map(|r|r.1).collect::<String>();after.insert_str(at-start,&text);}
 if after==before{return None;}
 Some(SourceEdit{path:module.path.clone(),start,end,before,after,reason:json!({"kind":"original-source-missing-or-stale-derived-state-effect-reified-across-normal-exits","actualOriginalClass":class.reference.name,"actualOriginalMethod":m.symbol,"actualOriginalSourceStateMember":member,"actualIndependentStateRelation":rule,"actualStateRelationContradictionsObserved":conflicts,"actualSourceBeforeStateValuesCapturedIndependently":true,"actualOriginalPostStateDependencies":after_deps,"actualNormalReturnAndFallthroughOwnershipPreserved":true,"actualPrimitiveSourceInsertions":primitive,"actualOriginalExceptionalUnwindNotModified":true,"actualNativeSourceExecutionStillRequired":true})})
}
/// Reify an independently expressed return computation directly at each
/// original normal return site, preserving any earlier receiver updates.
/// When original before/after phases differ, capture the exact independent
/// operands at entry rather than silently reading a later state.
fn return_reification(rule:&Value,class:&Class,m:&Method,module:&Module,rows:&[&Value],conflicts:usize,attribute_projection:bool)->Option<SourceEdit>{
 if m.symbol=="__init__"||rule["operation"]!="derived-return-expression"{return None;}
 let expr=&rule["expression"];let suffix=rule["id"].as_str().unwrap_or("return").chars().take(8).collect::<String>();
 let mut argument_mutation=false;
 fn argument_target(n:&Value,args:&[String])->bool{match k(n){"Name"=>n["id"].as_str().is_some_and(|id|args.iter().any(|a|a==id)),"Attribute"|"Subscript"=>argument_target(&n["value"],args),_=>false}}
 walk(&m.definition["body"],&mut |n|{match k(n){"Assign"=>{argument_mutation|=n["targets"].as_array().into_iter().flatten().any(|t|argument_target(t,&m.arguments));},"AnnAssign"|"AugAssign"=>argument_mutation|=argument_target(&n["target"],&m.arguments),"Call" if k(&n["func"])=="Attribute"&&matches!(n["func"]["attr"].as_str(),Some("append"|"extend"|"remove"|"clear"|"pop"|"update"|"insert"|"sort"|"reverse"))=>argument_mutation|=argument_target(&n["func"]["value"],&m.arguments),_=>{}}});
 let read_only=!argument_mutation&&!class.members.values().any(|r|r.writes.contains(&m.symbol))&&rows.iter().all(|r|r["actualOriginalPreState"]==r["actualOriginalPostState"]);
 let mut after_deps=BTreeSet::new();let mut before_deps=BTreeSet::new();state_contracts::generalized::after_dependencies(expr,&mut after_deps);state_contracts::generalized::before_dependencies(expr,&mut before_deps);let mut argument_deps=BTreeSet::new();state_contracts::generalized::argument_dependencies(expr,&mut argument_deps);
 let mut captures=BTreeMap::new();let mut entry=vec![];
 let rhs=if !read_only&&after_deps.is_empty()&&(!before_deps.is_empty()||!argument_deps.is_empty()){
  let text=state_contracts::generalized::python_expression(expr,class,m,&BTreeMap::new(),attribute_projection,0)?;
  let local=fresh_local(module,m,&format!("return_expected_{suffix}"));entry.push(format!("{local} = ({text})"));local
 }else{
  if !read_only{for(i,member)in before_deps.iter().enumerate(){if !scalar_before_member(class,member,rows){return None;}let local=fresh_local(module,m,&format!("return_prior_{suffix}_{i}"));entry.push(format!("{local} = {}.{member}",m.receiver));captures.insert(member.clone(),local);}}
  state_contracts::generalized::python_expression(expr,class,m,&captures,attribute_projection,0)?
 };
 let guard=if let Some(scope)=rule.get("condition"){
  let text=state_contracts::generalized::python_guard(&scope["guard"],class,m,&BTreeMap::new(),attribute_projection)?;
  let text=if scope["negated"]==true{format!("not ({text})")}else{text};
  if read_only{Some(text)}else{let local=fresh_local(module,m,&format!("return_guard_{suffix}"));entry.insert(0,format!("{local} = ({text})"));Some(local)}
 }else{None};
 let mut unsupported=false;walk(&m.definition["body"],&mut |n|{if matches!(k(n),"Yield"|"YieldFrom"|"FunctionDef"|"AsyncFunctionDef"|"Lambda"|"ClassDef"|"Try"|"TryStar"|"With"|"AsyncWith"){unsupported=true;}});if unsupported{return None;}
 let body=m.definition["body"].as_array()?;let last=body.last()?;
 let mut nodes=vec![];walk(&m.definition["body"],&mut |node|{if k(node)=="Return"{nodes.push(node.clone());}});
 let requires_entry=!entry.is_empty();let needs_fallthrough=!definitely_exits(last);
 let exit_layout=if requires_entry||needs_fallthrough{Some(normal_exit_sites(module,m)?)}else{None};
 if guard.is_some()&&!read_only&&entry.len()>1{
  let condition=entry.remove(0);let unit=if exit_layout.as_ref()?.2.contains('\t'){"\t"}else{"    "};let values=entry.drain(..).map(|row|format!("{unit}{row}")).collect::<Vec<_>>();entry.push(condition);entry.push(format!("if {}:",guard.as_ref()?));entry.extend(values);
 }
 // (start,end,before,after,priority): preserve every original byte except
 // exact return expression replacements and independently necessary captures.
 let mut patches=Vec::<(usize,usize,String,String,usize)>::new();
 if !entry.is_empty(){
  let first=body.first()?;let first=if m.docstring.is_some()&&k(first)=="Expr"{body.get(1)?}else{first};
  let at=span(&module.source,first)?.0;let indent=standalone_indent(&module.source,at)?;patches.push((at,at,String::new(),format!("{}\n{indent}",entry.join(&format!("\n{indent}"))),0));
 }
 for (ordinal,node)in nodes.iter().enumerate(){
  let(start,end)=span(&module.source,node)?;let original=module.source.get(start..end)?;
  let value=&node["value"];let original_value=if value.is_null(){"None".to_owned()}else{let(a,z)=span(&module.source,value)?;module.source.get(a..z)?.to_owned()};
  let mut has_call=false;if !value.is_null(){walk(value,&mut |n|has_call|=k(n)=="Call");}
  let source_previous=if has_call{
   // Preserve the actual original return expression's evaluation before
   // replacing only its independently contradicted value.
   let indent=standalone_indent(&module.source,start)?;let local=fresh_local(module,m,&format!("prior_return_{suffix}_{ordinal}"));patches.push((start,start,String::new(),format!("{local} = ({original_value})\n{indent}"),1));local
  }else{original_value.clone()};
  let desired=if let Some(guard)=&guard{format!("({rhs}) if ({guard}) else ({source_previous})")}else{format!("({rhs})")};
  if value.is_null(){patches.push((start,end,original.to_owned(),format!("return {desired}"),2));}
  else{let(a,z)=span(&module.source,value)?;patches.push((a,z,original_value,desired,2));}
 }
 if needs_fallthrough{
  let(_,fallthrough,indent)=exit_layout.as_ref()?;if let Some(at)=fallthrough{
   let prefix=if *at==module.source.len()&&!module.source.ends_with('\n'){"\n"}else{""};let text=if let Some(guard)=&guard{let unit=if indent.contains('\t'){"\t"}else{"    "};format!("{prefix}{indent}if {guard}:\n{indent}{unit}return ({rhs})\n")}else{format!("{prefix}{indent}return ({rhs})\n")};
   patches.push((*at,*at,String::new(),text,1));
  }
 }
 if patches.is_empty(){return None;}
 // Same-position entry captures and original-expression evaluation have a
 // causal order before the actual return value replacement.
 let mut insertions=BTreeMap::<usize,Vec<(usize,String)>>::new();let mut exact=vec![];
 for(a,z,before,after,priority)in patches{if a==z{insertions.entry(a).or_default().push((priority,after));}else if before!=after{exact.push((a,z,before,after,priority));}}
 for(a,mut rows)in insertions{rows.sort_by_key(|r|r.0);exact.push((a,a,String::new(),rows.into_iter().map(|r|r.1).collect::<String>(),0));}
 if exact.is_empty(){return None;}
 let start=exact.iter().map(|r|r.0).min()?;let end=exact.iter().map(|r|r.1).max()?;let before=module.source.get(start..end)?.to_owned();let mut after=before.clone();
 let primitive=exact.iter().map(|(a,z,before,after,priority)|json!({"startByte":a,"endByte":z,"before":before,"after":after,"actualInsertionPhase":priority})).collect::<Vec<_>>();
 exact.sort_by_key(|r|(std::cmp::Reverse(r.0),std::cmp::Reverse(r.1)));for(a,z,original,replacement,_)in exact{if after.get(a-start..z-start)!=Some(original.as_str()){return None;}after.replace_range(a-start..z-start,&replacement);}
 Some(SourceEdit{path:module.path.clone(),start,end,before,after,reason:json!({"kind":"original-source-derived-return-expression-reified-at-actual-exits","actualOriginalClass":class.reference.name,"actualOriginalMethod":m.symbol,"actualOriginalSourceStateMember":"$result","actualIndependentStateRelation":rule,"actualStateRelationContradictionsObserved":conflicts,"actualPrimitiveSourceInsertions":primitive,"actualOriginalPostStateDependencies":after_deps,"actualOriginalNormalExitSourceOwnership":true,"actualOriginalSourceCallEvaluationPreserved":true,"actualNativeSourceExecutionStillRequired":true})})
}
pub(super) fn candidates(class:&Class,module:&Module,linked:&BTreeMap<String,LinkedMethod>,observation:&Study)->Vec<SourceEdit>{
 let mut candidates=vec![];
 for (name,linked_method) in linked{
  let Some(m)=class.methods.get(name)else{continue;};let rows=observation.transitions.iter().filter(|r|r["actualOriginalMethod"]==*name&&r["actualOriginalNativeSourceStateOperationSucceeded"]==true).collect::<Vec<_>>();
  for rule in &linked_method.state_contracts{
   let Some(member)=rule["member"].as_str()else{continue;};
   let conflicts=rows.iter().filter(|r|r["actualOriginalStateTransitionContractAssessments"].as_array().into_iter().flatten().any(|a|a["contractId"]==rule["id"]&&a["matched"]==false&&a["actualViolationInheritedFromPreState"]!=true)).count();
   if conflicts==0{continue;}
   if rule["operation"]=="derived-return-expression"{
    if let Some(edit)=return_reification(rule,class,m,module,&rows,conflicts,false){candidates.push(edit);}
    if state_contracts::generalized::has_projection(&rule["expression"]){if let Some(edit)=return_reification(rule,class,m,module,&rows,conflicts,true){candidates.push(edit);}}
    continue;
   }
   let rhs=assignment_rhs(rule,m,class,&rows);let guard=condition(rule,m,class);
   if let Some(edit)=exit_reification(rule,class,m,module,&rows,conflicts,false){candidates.push(edit);}
   if rule["operation"]=="derived-expression"&&state_contracts::generalized::has_projection(&rule["expression"]){
    if let Some(edit)=exit_reification(rule,class,m,module,&rows,conflicts,true){candidates.push(edit);}
   }

   walk(&m.definition["body"],&mut |node|{
    if let Some(after)=&rhs{if receiver_write(node,m,member){
     match k(node){
      "Assign"|"AnnAssign"=>if let Some(edit)=exact_edit(module,&node["value"],after.clone(),reason(rule,class,m,conflicts,"original-source-state-equation-reified-at-receiver-assignment")){candidates.push(edit);},
      "AugAssign"=>if let Some(edit)=exact_edit(module,node,format!("{}.{} = {after}",m.receiver,member),reason(rule,class,m,conflicts,"original-source-state-equation-reified-at-augmented-assignment")){candidates.push(edit);},
      "Expr" if rule["operation"]=="clear"=>if let Some(edit)=exact_edit(module,node,format!("{}.{} = {after}",m.receiver,member),reason(rule,class,m,conflicts,"original-source-state-clear-equation-reified-at-mutation")){candidates.push(edit);},
      _=>{}
     }
    }}
    if k(node)=="Expr"&&receiver_write(node,m,member)&&matches!(rule["operation"].as_str(),Some("append"|"remove-one")){
     let action=if rule["operation"]=="append"{"append"}else{"remove"};if let Some(argument)=expression(&rule["operand"],m,class){let after=format!("{}.{}.{action}({argument})",m.receiver,member);if let Some(edit)=exact_edit(module,node,after,reason(rule,class,m,conflicts,"original-source-collection-transition-reified-at-owned-call")){candidates.push(edit);}}
    }
    if let Some(guard)=&guard{if k(node)=="If"{
     let yes=has_write(&node["body"],m,member);let no=has_write(&node["orelse"],m,member);
     if yes!=no{
      // A conditional relation is sufficient, not exclusive. Replacing
      // the entire source predicate is only a hypothesis; actual previous
      // and fresh outside-condition behavior must survive validation.
      let positive=if rule["operation"]=="unchanged"{!yes}else{yes};let after=if positive{guard.clone()}else{format!("not ({guard})")};
      if let Some(edit)=exact_edit(module,&node["test"],after,reason(rule,class,m,conflicts,"original-source-state-transition-guard-reified-at-owned-branch")){candidates.push(edit);}
     }
    }}
   });
  }
 }
 candidates
}
