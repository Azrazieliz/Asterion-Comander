//! Construct original receiver-state source repairs from independently
//! established transition equations and exact AST assignment/control-flow
//! ownership. The original source candidate must subsequently be reopened
//! and evaluated across both earlier and fresh reachable source states.
use super::*;
fn python_value(v:&Value)->Option<String>{match v{Value::Null=>Some("None".into()),Value::Bool(b)=>Some(if *b{"True"}else{"False"}.into()),Value::Number(n)=>Some(n.to_string()),Value::String(s)=>Some(quote(s)),Value::Array(a)=>Some(format!("[{}]",a.iter().map(python_value).collect::<Option<Vec<_>>>()?.join(", "))),Value::Object(o)=>Some(format!("{{{}}}",o.iter().map(|(k,v)|Some(format!("{}: {}",quote(k),python_value(v)?))).collect::<Option<Vec<_>>>()?.join(", ")))}}
fn expression(row:&Value,m:&Method,class:&Class)->Option<String>{match row["kind"].as_str()?{"literal"=>python_value(row.get("value")?),"argument"=>row["name"].as_str().filter(|n|m.arguments.iter().any(|a|a==*n)).map(str::to_owned),"member"=>row["name"].as_str().filter(|n|class.members.contains_key(*n)).map(|n|format!("{}.{n}",m.receiver)),_=>None}}
fn condition(rule:&Value,m:&Method,class:&Class)->Option<String>{let scope=rule.get("condition")?;let g=&scope["guard"];let op=match g["operator"].as_str()?{"eq"=>"==","ne"=>"!=","gt"=>">","ge"=>">=","lt"=>"<","le"=>"<=",_=>return None};let e=format!("({}) {op} ({})",expression(&g["left"],m,class)?,expression(&g["right"],m,class)?);Some(if scope["negated"]==true{format!("not ({e})")}else{e})}
fn assignment_rhs(rule:&Value,m:&Method,class:&Class,observed:&[&Value])->Option<String>{
 let member=rule["member"].as_str()?;let field=format!("{}.{member}",m.receiver);
 match rule["operation"].as_str()?{
  "assign"=>expression(&rule["operand"],m,class),"add"=>Some(format!("{field} + ({})",expression(&rule["operand"],m,class)?)),"subtract"=>Some(format!("{field} - ({})",expression(&rule["operand"],m,class)?)),"unchanged"=>Some(field.clone()),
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
pub(super) fn candidates(class:&Class,module:&Module,linked:&BTreeMap<String,LinkedMethod>,observation:&Study)->Vec<SourceEdit>{
 let mut candidates=vec![];
 for (name,linked_method) in linked{
  let Some(m)=class.methods.get(name)else{continue;};let rows=observation.transitions.iter().filter(|r|r["actualOriginalMethod"]==*name&&r["actualOriginalNativeSourceStateOperationSucceeded"]==true).collect::<Vec<_>>();
  for rule in &linked_method.state_contracts{
   let Some(member)=rule["member"].as_str()else{continue;};
   let conflicts=rows.iter().filter(|r|r["actualOriginalStateTransitionContractAssessments"].as_array().into_iter().flatten().any(|a|a["contractId"]==rule["id"]&&a["matched"]==false)).count();
   if conflicts==0{continue;}
   let rhs=assignment_rhs(rule,m,class,&rows);let guard=condition(rule,m,class);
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
